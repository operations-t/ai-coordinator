//! The web page through which an account without a direct protocol answers in a group chat.
//!
//! On a computer that is the account's own webview. A phone shows one account at a time, so there the Android plugin
//! opens a second page that is never put on the screen (see `BackgroundPages.kt`).

use super::*;
use std::time::Duration;

const PAGE_GONE: &str = "The account's page was closed. Tap Retry.";

pub(super) struct GroupPage {
  app: AppHandle,
  #[cfg(desktop)]
  webview: tauri::Webview,
  #[cfg(target_os = "android")]
  id: u64,
  /// Why the phone closed the page, once it did.
  #[cfg(target_os = "android")]
  lost: std::sync::OnceLock<String>,
  #[cfg(target_os = "android")]
  slot: Option<PageSlot>,
}

/// Scripts return JSON text, and the webview wraps that text in JSON once more.
pub(super) fn parse_page_result(raw: &str) -> Option<serde_json::Value> {
  if let Ok(inner) = serde_json::from_str::<String>(raw) {
    if let Ok(value) = serde_json::from_str(&inner) {
      return Some(value);
    }
  }
  serde_json::from_str(raw).ok()
}

#[cfg(desktop)]
impl GroupPage {
  pub(super) fn of_webview(app: &AppHandle, webview: tauri::Webview) -> Self {
    Self { app: app.clone(), webview }
  }

  pub(super) async fn url(&self) -> Option<Url> {
    self.webview.url().ok()
  }

  pub(super) async fn eval_json(&self, js: &str) -> Option<serde_json::Value> {
    SessionManager::eval_json_callback(&self.webview, js).await
  }

  /// Why the page can't be used any more.
  pub(super) fn lost_reason(&self) -> Option<String> {
    self.app.get_webview(self.webview.label()).is_none().then(|| PAGE_GONE.to_string())
  }

  async fn navigate(&self, url: &Url) -> bool {
    self.webview.navigate(url.clone()).is_ok()
  }

  async fn is_loading(&self) -> bool {
    #[cfg(target_os = "macos")]
    return platform::is_macos_webview_loading(&self.webview).await;
    #[cfg(not(target_os = "macos"))]
    false
  }
}

#[cfg(target_os = "android")]
impl GroupPage {
  /// Pages on the phone are opened for one answer and have no view of their own to tell apart.
  pub(super) const VIEW_ID: u64 = 0;

  pub(super) async fn open(app: &AppHandle, request: PageRequest) -> Result<Self, String> {
    let page = Self {
      app: app.clone(),
      id: request.payload.id,
      lost: std::sync::OnceLock::new(),
      slot: Some(request.slot),
    };
    let opening = platform::mobile::open_background_page(app, request.payload);
    tokio::time::timeout(Duration::from_secs(75), opening)
      .await
      .map_err(|_| "The site did not open in time. Check your connection, then tap Retry.".to_string())??;
    Ok(page)
  }

  pub(super) async fn url(&self) -> Option<Url> {
    let href = self.eval_json("JSON.stringify(location.href)").await?;
    Url::parse(href.as_str()?).ok()
  }

  pub(super) async fn eval_json(&self, js: &str) -> Option<serde_json::Value> {
    let call = platform::mobile::run_in_background_page(&self.app, self.id, js);
    match tokio::time::timeout(Duration::from_secs(8), call).await.ok()? {
      Ok(raw) => parse_page_result(&raw),
      Err(reason) => {
        let _ = self.lost.set(reason);
        None
      }
    }
  }

  /// Why the page can't be used any more.
  pub(super) fn lost_reason(&self) -> Option<String> {
    self.lost.get().map(|reason| if reason.trim().is_empty() { PAGE_GONE.to_string() } else { reason.clone() })
  }

  async fn navigate(&self, url: &Url) -> bool {
    let target = serde_json::Value::from(url.as_str());
    self
      .eval_json(&format!(
        "(() => {{ window.__maamLeaving = true; location.assign({target}); return 'true'; }})()"
      ))
      .await
      .is_some()
  }

  async fn is_loading(&self) -> bool {
    false
  }
}

#[cfg(target_os = "android")]
impl Drop for GroupPage {
  fn drop(&mut self) {
    let (app, id, slot) = (self.app.clone(), self.id, self.slot.take());
    tauri::async_runtime::spawn(async move {
      let closing = platform::mobile::close_background_page(&app, id);
      let _ = tokio::time::timeout(Duration::from_secs(5), closing).await;
      // The next page may use another proxy, so its turn only comes once this one is gone.
      drop(slot);
    });
  }
}

impl GroupPage {
  /// Waits until the page has loaded after a click or a new address.
  async fn wait_settled(&self, max_ticks: usize) {
    tokio::time::sleep(Duration::from_millis(600)).await;
    for _ in 0..max_ticks {
      if !self.is_loading().await {
        let ready = self
          .eval_json("JSON.stringify(document.readyState === 'complete' && !window.__maamLeaving)")
          .await;
        if ready.and_then(|value| value.as_bool()) == Some(true) {
          return;
        }
      }
      tokio::time::sleep(Duration::from_millis(300)).await;
    }
  }

  pub(super) async fn go_to(&self, url: &Url, max_ticks: usize) -> bool {
    if !self.navigate(url).await {
      return false;
    }
    self.wait_settled(max_ticks).await;
    true
  }

  /// Presses the site's own "New chat" button, if it has one.
  pub(super) async fn press_new_chat(&self, adapter: &SiteAdapterConfig) -> bool {
    if adapter.new_chat_selectors.is_empty() {
      return false;
    }
    let pressed = self
      .eval_json(&build_new_chat_click_js(adapter))
      .await
      .and_then(|value| value.get("clicked").and_then(|clicked| clicked.as_bool()))
      .unwrap_or(false);
    if pressed {
      self.wait_settled(14).await;
    }
    pressed
  }

  /// Agent sites show a short status line until they are connected. Messages sent before that get lost.
  pub(super) async fn wait_connected(&self) {
    // A webview that was in the background for a while has to notice that it is needed again.
    let wake = if cfg!(desktop) {
      "window.dispatchEvent(new Event('focus'));
        document.dispatchEvent(new Event('visibilitychange'));
        window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }));"
    } else {
      ""
    };
    let js = format!(
      r#"(() => {{
      try {{
        {wake}
        const head = ((document.body && document.body.innerText) || '').slice(0, 900);
        return JSON.stringify(/(?:^|\n)\s*(?:connecting|reconnecting|warming up|starting|offline)\b[^\n]{{0,24}}(?:\n|$)/i.test(head));
      }} catch (_) {{
        return JSON.stringify(false);
      }}
    }})()"#
    );
    for attempt in 0..19 {
      let connecting = self.eval_json(&js).await.and_then(|value| value.as_bool()).unwrap_or(false);
      if attempt == 0 {
        tokio::time::sleep(Duration::from_millis(380)).await;
      }
      if !connecting {
        return;
      }
      tokio::time::sleep(Duration::from_millis(500)).await;
    }
  }

  /// Adds files to the message box. Returns the names of those the page did not take.
  pub(super) async fn attach_files(&self, adapter: &SiteAdapterConfig, files: &[PageFile]) -> Vec<String> {
    const PIECE_BYTES: usize = 768 * 1024;
    if files.is_empty() {
      return Vec::new();
    }
    let all: Vec<(usize, &str, &str)> = files
      .iter()
      .enumerate()
      .map(|(slot, file)| (slot, file.name.as_str(), file.mime.as_str()))
      .collect();
    let mut missing: Vec<String> = files.iter().map(|file| file.name.clone()).collect();
    for (slot, file) in files.iter().enumerate() {
      for piece in file.bytes.chunks(PIECE_BYTES) {
        if self.eval_json(&build_group_file_piece_js(slot, piece)).await.is_none() {
          return missing;
        }
      }
    }
    if self.attach_handed_over(adapter, &all).await {
      missing.clear();
    } else if all.len() > 1 {
      // Some sites take only one file at a time.
      missing.clear();
      for file in &all {
        if !self.attach_handed_over(adapter, std::slice::from_ref(file)).await {
          missing.push(file.1.to_string());
        }
      }
    }
    let _ = self.eval_json("(() => { delete window.__maamFiles; return 'true'; })()").await;
    missing
  }

  async fn attach_handed_over(&self, adapter: &SiteAdapterConfig, files: &[(usize, &str, &str)]) -> bool {
    let flag = |value: &serde_json::Value, name: &str| value.get(name).and_then(|v| v.as_bool()).unwrap_or(false);
    let started = self.eval_json(&build_group_attach_files_js(adapter, files)).await;
    if !started.is_some_and(|value| flag(&value, "ok")) {
      return false;
    }
    let mut attached = false;
    for tick in 0..40 {
      tokio::time::sleep(Duration::from_millis(300)).await;
      let Some(look) = self.eval_json(GROUP_FILES_ATTACHED_JS).await else {
        break;
      };
      attached = flag(&look, "taken") || flag(&look, "shown");
      // A page that shows nothing may still have taken the file, so it gets a few seconds before we move on.
      if flag(&look, "tried") && !flag(&look, "busy") && (flag(&look, "shown") || tick >= 12) {
        break;
      }
    }
    attached
  }
}

pub(super) struct PageFile {
  pub(super) name: String,
  pub(super) mime: String,
  pub(super) bytes: Vec<u8>,
}

/// How many hidden pages a phone may have at a time.
#[cfg(any(target_os = "android", test))]
const MAX_HIDDEN_PAGES: usize = 2;

/// Hands out the places for hidden pages. Pages that are open together must share one proxy, because Android knows only
/// one for all web pages of an app.
#[cfg(any(target_os = "android", test))]
#[derive(Default)]
pub(super) struct PageSlots {
  /// The proxy of every page that has a place.
  taken: std::sync::Mutex<Vec<Option<String>>>,
  freed: tokio::sync::Notify,
}

#[cfg(any(target_os = "android", test))]
pub(super) struct PageSlot {
  slots: Arc<PageSlots>,
  proxy: Option<String>,
}

#[cfg(any(target_os = "android", test))]
impl PageSlots {
  pub(super) async fn take(self: &Arc<Self>, proxy: Option<String>) -> PageSlot {
    loop {
      let freed = self.freed.notified();
      tokio::pin!(freed);
      // Listens before it looks, so a place that gets free in between is not missed.
      freed.as_mut().enable();
      {
        let mut taken = self.taken.lock().unwrap_or_else(|e| e.into_inner());
        if taken.len() < MAX_HIDDEN_PAGES && taken.iter().all(|other| *other == proxy) {
          taken.push(proxy.clone());
          return PageSlot { slots: Arc::clone(self), proxy };
        }
      }
      freed.await;
    }
  }
}

#[cfg(any(target_os = "android", test))]
impl Drop for PageSlot {
  fn drop(&mut self) {
    let mut taken = self.slots.taken.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(index) = taken.iter().position(|proxy| *proxy == self.proxy) {
      taken.swap_remove(index);
    }
    drop(taken);
    self.slots.freed.notify_waiters();
  }
}

/// A page that has its place and can be opened now.
#[cfg(target_os = "android")]
pub(super) struct PageRequest {
  payload: platform::mobile::OpenBackgroundPagePayload,
  slot: PageSlot,
}

/// Sites wait for the next frame before they show new text. Nobody draws a hidden page, so frames can stay out.
#[cfg(target_os = "android")]
const HIDDEN_PAGE_FRAMES_JS: &str = r#"(() => {
  if (window !== window.top) return;
  const request = window.requestAnimationFrame.bind(window);
  const cancel = window.cancelAnimationFrame.bind(window);
  const waiting = new Map();
  let lastId = 0;
  const forget = (id) => {
    const entry = waiting.get(id);
    if (!entry) return false;
    waiting.delete(id);
    cancel(entry.frame);
    clearTimeout(entry.timer);
    return true;
  };
  window.requestAnimationFrame = (callback) => {
    const id = ++lastId;
    const run = (now) => { if (forget(id)) callback(now); };
    waiting.set(id, { frame: request(run), timer: setTimeout(() => run(performance.now()), 250) });
    return id;
  };
  window.cancelAnimationFrame = (id) => { forget(id); };
})();"#;

#[cfg(target_os = "android")]
impl SessionManager {
  /// Waits until the phone has room for this member's page.
  pub(super) async fn request_group_page(
    &self,
    group_id: &str,
    member_key: &AccountKey,
  ) -> Result<PageRequest, String> {
    let (account, spec, start_url, proxy) = {
      let locked = self.inner.lock().await;
      let account = Self::find_group_member_account_locked(&locked, member_key)
        .filter(|account| {
          !locked.store.pending_cleanup.iter().any(|key| {
            key.provider_id == account.provider_id && key.uuid == account.uuid
          })
        })
        .ok_or_else(|| "This account was removed from the app.".to_string())?
        .clone();
      if account.auth_state == AuthState::LoggedOut {
        return Err("This account is signed out. Open it and sign in, then tap Retry.".to_string());
      }
      let spec = resolve_provider(&account.provider_id)
        .filter(|spec| spec.info.enabled)
        .ok_or_else(|| "This site is switched off in the app.".to_string())?;
      let start_url = Self::bound_thread_url_locked(&locked, group_id, member_key)
        .filter(|url| matches!(classify_top_level_url(&spec, url, false), NavigationDecision::AllowHttps))
        .map(|url| url.to_string())
        .unwrap_or_else(|| spec.info.entry_url.clone());
      let proxy = Self::resolve_account_effective_proxy(&locked.store, &account)?;
      (account, spec, start_url, proxy)
    };
    let proxy_url = proxy
      .as_ref()
      .map(crate::proxy_bridge::resolve_local_http_proxy)
      .transpose()?
      .map(|url| platform::format_account_proxy(&url));
    let timezone_js = account
      .timezone
      .as_deref()
      .map(platform::build_timezone_override_init_js)
      .unwrap_or_default();
    let payload = platform::mobile::OpenBackgroundPagePayload {
      id: self.view_counter.fetch_add(1, Ordering::SeqCst),
      provider_id: account.provider_id.as_str().to_string(),
      uuid: account.uuid,
      url: start_url,
      allowed_hosts: spec.allowed_hosts,
      proxy_url: proxy_url.clone(),
      start_script: format!("{timezone_js}\n{HIDDEN_PAGE_FRAMES_JS}\n{}", site_adapters::NET_HOOK_INIT_JS),
    };
    let slot = self.group_page_slots.take(proxy_url).await;
    Ok(PageRequest { payload, slot })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn page_results_are_unwrapped() {
    let wrapped = serde_json::to_string(r#"{"ok":true}"#).unwrap();
    assert_eq!(parse_page_result(&wrapped), Some(serde_json::json!({ "ok": true })));
    assert_eq!(parse_page_result("true"), Some(serde_json::json!(true)));
    assert_eq!(parse_page_result(r#""plain text""#), Some(serde_json::json!("plain text")));
    assert_eq!(parse_page_result(""), None);
  }

  #[tokio::test]
  async fn hidden_pages_share_a_proxy_and_wait_for_their_turn() {
    let slots = Arc::new(PageSlots::default());
    let waits = |proxy: Option<&str>| {
      let (slots, proxy) = (Arc::clone(&slots), proxy.map(str::to_owned));
      async move { tokio::time::timeout(Duration::from_millis(30), slots.take(proxy)).await.is_err() }
    };
    let first = slots.take(None).await;
    assert!(waits(Some("http://127.0.0.1:1")).await);
    let second = slots.take(None).await;
    assert!(waits(None).await);

    let next = tokio::spawn({
      let slots = Arc::clone(&slots);
      async move { slots.take(Some("http://127.0.0.1:1".to_string())).await }
    });
    drop(first);
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!next.is_finished());
    drop(second);
    let next = tokio::time::timeout(Duration::from_secs(1), next).await.unwrap().unwrap();
    assert!(waits(None).await);
    drop(next);
    assert!(!waits(None).await);
  }
}
