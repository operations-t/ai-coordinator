package com.ldjx.accountmanager

import androidx.webkit.ProxyConfig
import androidx.webkit.ProxyController
import androidx.webkit.WebViewFeature
import java.util.concurrent.Executor

/** The proxy Android uses for web pages. There is only one setting, and it counts for every page of the app. */
internal object WebViewProxy {
    val isSupported: Boolean
        get() = WebViewFeature.isFeatureSupported(WebViewFeature.PROXY_OVERRIDE)

    /** The same proxy always gives the same text, so two accounts can be compared. Empty means no proxy. */
    fun ruleOf(proxyUrl: String?): String = proxyUrl?.trim()?.trimEnd('/').orEmpty()

    private fun isSupportedRule(rule: String): Boolean {
        if (rule.isEmpty() || rule.any { it.isWhitespace() } || rule.contains('@')) {
            return false
        }
        val lower = rule.lowercase()
        return lower.startsWith("http://") ||
            lower.startsWith("https://") ||
            lower.startsWith("socks://") ||
            lower.startsWith("socks4://") ||
            lower.startsWith("socks5://")
    }

    /** Throws when the phone or the rule can't be used. */
    fun set(rule: String, executor: Executor, onReady: () -> Unit) {
        check(isSupported && isSupportedRule(rule))
        val cfg = ProxyConfig.Builder()
            .addProxyRule(rule)
            .addBypassRule("localhost")
            .addBypassRule("127.0.0.1")
            .addBypassRule("[::1]")
            .addBypassRule("tauri.localhost")
            .addBypassRule("*.localhost")
            .build()
        ProxyController.getInstance().setProxyOverride(cfg, executor) { onReady() }
    }

    fun clear(executor: Executor, onReady: () -> Unit) {
        ProxyController.getInstance().clearProxyOverride(executor) { onReady() }
    }
}
