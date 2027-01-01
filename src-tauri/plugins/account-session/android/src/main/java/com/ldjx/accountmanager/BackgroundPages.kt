package com.ldjx.accountmanager

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.os.Message
import android.view.View
import android.webkit.GeolocationPermissions
import android.webkit.JsPromptResult
import android.webkit.JsResult
import android.webkit.PermissionRequest
import android.webkit.RenderProcessGoneDetail
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import java.util.concurrent.Executor

/**
 * Pages that answer in group chats for accounts that only work through their website.
 *
 * Each page runs in the account's own profile, so it is signed in like the page the user opens, but it is never put
 * on the screen. It can't open windows, show dialogs, use the camera or location, or leave the account's sites.
 * Everything in here runs on the main thread.
 */
internal object BackgroundPages {
    private const val OPEN_TIMEOUT_MS = 45_000L

    /** How long a page that shows something already may take for the rest. */
    private const val FINISH_TIMEOUT_MS = 12_000L
    private const val MAX_REMEMBERED_REASONS = 8

    class Request(
        val id: Long,
        val providerId: String,
        val uuid: String,
        val url: String,
        val allowedHosts: List<String>,
        val proxyRule: String,
        val startScript: String,
    )

    private class Page(val request: Request, val view: WebView, private var onLoaded: ((String?) -> Unit)?) {
        val waitingScripts = LinkedHashSet<(String?, String?) -> Unit>()
        var isShowing = false

        fun finishLoading(error: String?) {
            val done = onLoaded ?: return
            onLoaded = null
            done(error)
        }
    }

    private val pages = LinkedHashMap<Long, Page>()

    /** Why a page is gone, kept until its group chat member asks. */
    private val closeReasons = LinkedHashMap<Long, String>()
    private val handler = Handler(Looper.getMainLooper())
    private val mainExecutor = Executor { handler.post(it) }

    val needsProxy: Boolean get() = pages.values.any { it.request.proxyRule.isNotEmpty() }

    /** Calls [done] with null once the page has loaded, or with the reason why it can't be used. */
    fun open(context: Context, request: Request, done: (String?) -> Unit) {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
            done("Update \"Android System WebView\" in the Play Store to use this account in a group chat. Then tap Retry.")
            return
        }
        val visible = AccountSessionCoordinator.currentActiveSpec()
        if (visible != null && WebViewProxy.ruleOf(visible.proxyUrl) != request.proxyRule) {
            done("The account page that is open uses another proxy. Close it, then tap Retry.")
            return
        }
        // Pages kept for a quick return never go through a proxy.
        if (request.proxyRule.isNotEmpty()) RecentAccountPages.discardAll()

        val page = try {
            Page(request, createView(context.applicationContext, request), done)
        } catch (error: Throwable) {
            done("The account page could not be opened: ${error.message ?: error.javaClass.simpleName}")
            return
        }
        pages[request.id] = page
        handler.postDelayed({
            if (pages[request.id] === page && !page.isShowing) {
                close(request.id, "The site did not open in time. Check your connection, then tap Retry.")
            }
        }, OPEN_TIMEOUT_MS)
        connect(request.proxyRule) { ready ->
            when {
                pages[request.id] !== page -> Unit
                ready -> page.view.loadUrl(request.url)
                else -> close(request.id, "This account's proxy can't be used on this phone. Check it in the account's settings.")
            }
        }
    }

    /** Calls [done] with the script's result as JSON text, or with null and the reason why there is none. */
    fun run(id: Long, script: String, done: (String?, String?) -> Unit) {
        val page = pages[id]
        if (page == null) {
            done(null, closeReasons.remove(id) ?: "The account page was closed. Tap Retry.")
            return
        }
        page.waitingScripts.add(done)
        page.view.evaluateJavascript(script) { result ->
            if (page.waitingScripts.remove(done)) done(result, null)
        }
    }

    fun close(id: Long, reason: String? = null) {
        val page = pages.remove(id) ?: return
        if (reason != null) {
            closeReasons[id] = reason
            while (closeReasons.size > MAX_REMEMBERED_REASONS) closeReasons.remove(closeReasons.keys.first())
        }
        val message = reason ?: "The account page was closed. Tap Retry."
        page.finishLoading(message)
        val waiting = page.waitingScripts.toList()
        page.waitingScripts.clear()
        waiting.forEach { it(null, message) }
        page.view.stopLoading()
        page.view.destroy()
        if (page.request.proxyRule.isNotEmpty() && !needsProxy && !AccountWebActivity.isUsingProxy()) {
            runCatching { WebViewProxy.clear(mainExecutor) {} }
        }
    }

    fun closeProfile(uuid: String) = closeWhere("The account was changed. Tap Retry.") { it.uuid == uuid }

    /** The user opens an account with another proxy: the page on the screen goes first. */
    fun closeOtherProxies(rule: String) = closeWhere(
        "Stopped because you opened an account that uses another proxy. Tap Retry.",
    ) { it.proxyRule != rule }

    private fun closeWhere(reason: String, matches: (Request) -> Boolean) {
        pages.values.map { it.request }.filter(matches).forEach { close(it.id, reason) }
    }

    /** Set every time, even if nothing changes: the answer only comes once the proxy counts for every page. */
    private fun connect(proxyRule: String, ready: (Boolean) -> Unit) {
        try {
            when {
                proxyRule.isNotEmpty() -> WebViewProxy.set(proxyRule, mainExecutor) { ready(true) }
                WebViewProxy.isSupported -> WebViewProxy.clear(mainExecutor) { ready(true) }
                else -> ready(true)
            }
        } catch (_: Throwable) {
            ready(false)
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun createView(context: Context, request: Request): WebView {
        val view = WebView(context)
        try {
            WebViewCompat.setProfile(view, request.uuid)
            val profile = WebViewCompat.getProfile(view)
            check(profile.name == request.uuid) { "profile verification failed" }
            profile.cookieManager.setAcceptCookie(true)
            profile.cookieManager.setAcceptThirdPartyCookies(view, true)
            view.settings.apply {
                javaScriptEnabled = true
                domStorageEnabled = true
                databaseEnabled = true
                setSupportMultipleWindows(true)
                javaScriptCanOpenWindowsAutomatically = false
                allowFileAccess = false
                allowContentAccess = false
                mediaPlaybackRequiresUserGesture = true
                useWideViewPort = AccountWebActivity.usesWideViewport(request.providerId)
                loadWithOverviewMode = useWideViewPort
                mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
                userAgentString = AccountWebActivity.sanitizeAndroidUserAgent(userAgentString)
            }
            if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
                WebViewCompat.addDocumentStartJavaScript(view, request.startScript, setOf("*"))
            }
            view.isFocusable = false
            view.isFocusableInTouchMode = false
            view.webViewClient = PageClient(request)
            view.webChromeClient = SilentChromeClient
            // Without a size the site would lay itself out for a screen of 0 x 0.
            val screen = context.resources.displayMetrics
            view.measure(
                View.MeasureSpec.makeMeasureSpec(screen.widthPixels, View.MeasureSpec.EXACTLY),
                View.MeasureSpec.makeMeasureSpec(screen.heightPixels, View.MeasureSpec.EXACTLY),
            )
            view.layout(0, 0, screen.widthPixels, screen.heightPixels)
            return view
        } catch (error: Throwable) {
            view.destroy()
            throw error
        }
    }

    private class PageClient(private val request: Request) : WebViewClient() {
        private fun pageOf(view: WebView) = pages[request.id]?.takeIf { it.view === view }

        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
            if (request.isForMainFrame) {
                !AccountSessionCoordinator.hostMatchesAllowed(request.url, this.request.allowedHosts)
            } else {
                request.url?.scheme?.lowercase() !in setOf("http", "https", "about", "blob", "data")
            }

        override fun onPageStarted(view: WebView, url: String?, favicon: Bitmap?) {
            if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
                view.evaluateJavascript(request.startScript, null)
            }
        }

        override fun onPageCommitVisible(view: WebView, url: String?) {
            val page = pageOf(view) ?: return
            if (page.isShowing) return
            page.isShowing = true
            handler.postDelayed({ page.finishLoading(null) }, FINISH_TIMEOUT_MS)
        }

        override fun onPageFinished(view: WebView, url: String?) {
            val page = pageOf(view) ?: return
            page.isShowing = true
            page.finishLoading(null)
        }

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (!request.isForMainFrame || pageOf(view) == null) return
            close(this.request.id, "The site could not be opened. Check your connection, then tap Retry. (${error.description})")
        }

        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            if (pageOf(view) != null) {
                close(request.id, "The phone closed the account page to free memory. Tap Retry.")
            }
            return true
        }
    }

    /** Nobody can see these pages, so nothing in them may ask, open or show anything. */
    private object SilentChromeClient : WebChromeClient() {
        override fun onCreateWindow(view: WebView, isDialog: Boolean, isUserGesture: Boolean, resultMsg: Message?) = false

        override fun onJsAlert(view: WebView, url: String?, message: String?, result: JsResult): Boolean {
            result.cancel()
            return true
        }

        override fun onJsConfirm(view: WebView, url: String?, message: String?, result: JsResult): Boolean {
            result.cancel()
            return true
        }

        override fun onJsPrompt(
            view: WebView,
            url: String?,
            message: String?,
            defaultValue: String?,
            result: JsPromptResult,
        ): Boolean {
            result.cancel()
            return true
        }

        override fun onJsBeforeUnload(view: WebView, url: String?, message: String?, result: JsResult): Boolean {
            result.confirm()
            return true
        }

        override fun onPermissionRequest(request: PermissionRequest) = request.deny()

        override fun onGeolocationPermissionsShowPrompt(origin: String?, callback: GeolocationPermissions.Callback?) {
            callback?.invoke(origin, false, false)
        }

        override fun onShowFileChooser(
            webView: WebView,
            filePathCallback: ValueCallback<Array<Uri>>,
            fileChooserParams: FileChooserParams?,
        ): Boolean {
            filePathCallback.onReceiveValue(null)
            return true
        }
    }
}
