(() => {
  const SAVE_KEY = "saves/iso_save.json";
  const AT_KEY = "saves/iso_save_at";
  const SESSION_KEY = "saves/iso_cloud_session";
  const PUSH_DELAY_MS = 5000;
  const PULL_TIMEOUT_MS = 4000;
  const cfg = window.ISO_CLOUD || {};
  const enabled = Boolean(cfg.url && cfg.anonKey) && window.localStorage.getItem("saves/iso_flush") === "0";
  let pushTimer = 0;
  let pushing = false;

  const readSession = () => {
    try { return JSON.parse(window.localStorage.getItem(SESSION_KEY)); } catch { return null; }
  };

  const storeSession = (body) => {
    const session = {
      access_token: body.access_token,
      refresh_token: body.refresh_token,
      expires_at: Date.now() + (body.expires_in || 3600) * 1000 - 60000,
    };
    window.localStorage.setItem(SESSION_KEY, JSON.stringify(session));
    return session;
  };

  const authCall = async (path, payload) => {
    const response = await fetch(`${cfg.url}/auth/v1/${path}`, {
      method: "POST",
      headers: { apikey: cfg.anonKey, "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    if (!response.ok) throw new Error(`auth ${response.status}`);
    return storeSession(await response.json());
  };

  const session = async () => {
    const current = readSession();
    if (current && current.expires_at > Date.now()) return current;
    if (current && current.refresh_token) {
      try { return await authCall("token?grant_type=refresh_token", { refresh_token: current.refresh_token }); } catch {}
    }
    return authCall("signup", {});
  };

  const rest = async (method, query, body) => {
    const { access_token } = await session();
    return fetch(`${cfg.url}/rest/v1/saves${query}`, {
      method,
      headers: {
        apikey: cfg.anonKey,
        Authorization: `Bearer ${access_token}`,
        "Content-Type": "application/json",
        Prefer: "resolution=merge-duplicates,return=minimal",
      },
      body,
    });
  };

  const pull = async () => {
    const response = await rest("GET", "?select=data,updated_at&limit=1");
    if (!response.ok) return;
    const [row] = await response.json();
    if (!row) return;
    const localAt = Date.parse(window.localStorage.getItem(AT_KEY) || "") || 0;
    const hasLocal = window.localStorage.getItem(SAVE_KEY) !== null;
    if (!hasLocal || Date.parse(row.updated_at) > localAt) {
      window.localStorage.setItem(SAVE_KEY, row.data);
      window.localStorage.setItem(AT_KEY, row.updated_at);
    }
  };

  const push = async () => {
    const data = window.localStorage.getItem(SAVE_KEY);
    if (data === null || pushing) return;
    pushing = true;
    try {
      const at = new Date().toISOString();
      const { access_token } = await session();
      const user = JSON.parse(atob(access_token.split(".")[1].replace(/-/g, "+").replace(/_/g, "/"))).sub;
      const response = await rest("POST", "?on_conflict=user_id", JSON.stringify({ user_id: user, data, updated_at: at }));
      if (response.ok) window.localStorage.setItem(AT_KEY, at);
    } catch {}
    pushing = false;
  };

  const schedulePush = () => {
    window.clearTimeout(pushTimer);
    pushTimer = window.setTimeout(push, PUSH_DELAY_MS);
  };

  window.isoCloudReady = (async () => {
    if (!enabled) return;
    try {
      await Promise.race([pull(), new Promise((_, stop) => setTimeout(stop, PULL_TIMEOUT_MS))]);
    } catch {}
    const writeLocal = window.Storage.prototype.setItem;
    window.Storage.prototype.setItem = function (key, value) {
      writeLocal.call(this, key, value);
      if (this === window.localStorage && key === SAVE_KEY) schedulePush();
    };
    document.addEventListener("visibilitychange", () => {
      if (document.visibilityState === "hidden" && pushTimer) {
        window.clearTimeout(pushTimer);
        pushTimer = 0;
        push();
      }
    });
  })();
})();
