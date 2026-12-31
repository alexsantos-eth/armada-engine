(() => {
  const SAVE_KEY = "saves/iso_save.json";
  const AT_KEY = "saves/iso_save_at";
  const SESSION_KEY = "saves/iso_cloud_session";
  const EMAIL_KEY = "saves/iso_cloud_email";
  const PUSH_DELAY_MS = 5000;
  const PULL_TIMEOUT_MS = 4000;
  const cfg = window.ISO_CLOUD || {};
  const enabled = Boolean(cfg.url && cfg.anonKey) && window.localStorage.getItem("saves/iso_flush") === "0";
  let pushTimer = 0;
  let pushing = false;

  const readSession = () => {
    try { return JSON.parse(window.localStorage.getItem(SESSION_KEY)); } catch { return null; }
  };

  const jwtClaims = (token) => {
    try { return JSON.parse(atob(token.split(".")[1].replace(/-/g, "+").replace(/_/g, "/"))); } catch { return {}; }
  };

  const noteEmail = (token) => {
    const claims = jwtClaims(token);
    if (!claims.is_anonymous && claims.email) window.localStorage.setItem(EMAIL_KEY, claims.email);
    else window.localStorage.removeItem(EMAIL_KEY);
  };

  const storeSession = (body) => {
    const session = {
      access_token: body.access_token,
      refresh_token: body.refresh_token,
      expires_at: Date.now() + (body.expires_in || 3600) * 1000 - 60000,
    };
    window.localStorage.setItem(SESSION_KEY, JSON.stringify(session));
    noteEmail(session.access_token);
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

  const takeCallback = () => {
    const params = new URLSearchParams(window.location.hash.replace(/^#/, ""));
    if (!params.has("access_token") && !params.has("error_code")) return "";
    const failure = params.get("error_code") || "";
    if (params.has("access_token")) storeSession({ access_token: params.get("access_token"), refresh_token: params.get("refresh_token"), expires_in: Number(params.get("expires_in")) || 3600 });
    window.history.replaceState(null, "", window.location.pathname + window.location.search);
    return failure;
  };

  const signInWithGoogle = async (link) => {
    const back = encodeURIComponent(window.location.origin + window.location.pathname);
    if (link) {
      const { access_token } = await session();
      const response = await fetch(`${cfg.url}/auth/v1/user/identities/authorize?provider=google&redirect_to=${back}&skip_http_redirect=true`, {
        headers: { apikey: cfg.anonKey, Authorization: `Bearer ${access_token}` },
      });
      if (response.ok) {
        window.location.assign((await response.json()).url);
        return;
      }
    }
    window.localStorage.removeItem(SESSION_KEY);
    window.location.assign(`${cfg.url}/auth/v1/authorize?provider=google&redirect_to=${back}`);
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
      const user = jwtClaims(access_token).sub;
      const response = await rest("POST", "?on_conflict=user_id", JSON.stringify({ user_id: user, data, updated_at: at }));
      if (response.ok) window.localStorage.setItem(AT_KEY, at);
    } catch {}
    pushing = false;
  };

  const schedulePush = () => {
    window.clearTimeout(pushTimer);
    pushTimer = window.setTimeout(push, PUSH_DELAY_MS);
  };

  const status = () => {
    if (!enabled) return 0;
    const current = readSession();
    return current && !jwtClaims(current.access_token).is_anonymous ? 2 : 1;
  };

  window.isoCloud = {
    status,
    logout: () => {
      for (const key of [SESSION_KEY, EMAIL_KEY, SAVE_KEY, AT_KEY]) window.localStorage.removeItem(key);
      window.location.reload();
    },
    login: async () => {
      await push();
      const current = readSession();
      await signInWithGoogle(Boolean(current && jwtClaims(current.access_token).is_anonymous));
    },
  };

  window.isoCloudReady = (async () => {
    if (!enabled) return;
    const failure = takeCallback();
    const wantsLogin = new URL(window.location.href).searchParams.has("login");
    if (failure === "identity_already_exists") return signInWithGoogle(false);
    if (wantsLogin && !failure) {
      const current = readSession();
      const anonymous = current && jwtClaims(current.access_token).is_anonymous;
      return signInWithGoogle(Boolean(anonymous));
    }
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
