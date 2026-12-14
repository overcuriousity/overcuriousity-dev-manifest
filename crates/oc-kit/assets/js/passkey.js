const supported = () =>
  typeof window.PublicKeyCredential === "function" &&
  typeof PublicKeyCredential.parseCreationOptionsFromJSON === "function";

async function postJSON(url, body) {
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: body === undefined ? "" : JSON.stringify(body),
    credentials: "same-origin",
  });
  if (!res.ok) throw new Error(await res.text());
  return res;
}

function notify(text) {
  const live = document.getElementById("oc-live");
  if (live) live.textContent = text;
}

const CANNOT_STORE = "This key cannot store a passkey. Use a key or password manager that supports passkeys.";

// The message for a passkey the browser did not create. Registration requires a discoverable
// credential: an authenticator that cannot keep one fails with ConstraintError (or
// NotSupportedError), and a browser that offers no usable authenticator ends in
// NotAllowedError, as a cancel does.
export function registrationMessage(error) {
  switch (error?.name) {
    case "ConstraintError":
    case "NotSupportedError":
      return CANNOT_STORE;
    case "NotAllowedError":
      return "No passkey was added. If your key cannot store a passkey, use a key or password manager that supports passkeys.";
    default:
      return "The passkey could not be added. Try again.";
  }
}

function showRegistrationError(text) {
  const box = document.getElementById("oc-passkey-error");
  if (!box) return notify(text);
  box.querySelector(".oc-notice__text").textContent = text;
  box.hidden = false;
}

async function register(button) {
  document.getElementById("oc-passkey-error")?.setAttribute("hidden", "");
  const start = await (await postJSON("/auth/passkeys/register/start")).json();
  const options = PublicKeyCredential.parseCreationOptionsFromJSON(start.publicKey);
  let cred;
  try {
    cred = await navigator.credentials.create({ publicKey: options });
  } catch (e) {
    showRegistrationError(registrationMessage(e));
    return;
  }
  const label = button.dataset.name || "Passkey";
  const res = await postJSON(`/auth/passkeys/register/finish?name=${encodeURIComponent(label)}`, cred.toJSON());
  const list = document.getElementById("oc-passkey-list");
  if (list) {
    list.outerHTML = await res.text();
    // Markup inserted outside htmx needs htmx and this module to bind it.
    const fresh = document.getElementById("oc-passkey-list");
    window.htmx?.process(fresh);
    init(fresh);
  }
  notify("Passkey added");
}

async function login(button) {
  const start = await (await postJSON("/auth/passkeys/login/start")).json();
  const options = PublicKeyCredential.parseRequestOptionsFromJSON(start.publicKey);
  const cred = await navigator.credentials.get({ publicKey: options });
  const next = encodeURIComponent(button.dataset.next || "/");
  const res = await postJSON(`/auth/passkeys/login/finish?next=${next}`, cred.toJSON());
  window.location.assign((await res.json()).next);
}

function init(root = document) {
  for (const b of root.querySelectorAll("[data-oc-passkey]")) {
    if (!supported()) {
      b.hidden = true;
      continue;
    }
    if (b.dataset.ocBound) continue;
    b.dataset.ocBound = "1";
    b.addEventListener("click", async () => {
      b.setAttribute("aria-busy", "true");
      try {
        await (b.dataset.ocPasskey === "register" ? register(b) : login(b));
      } catch {
        notify("The passkey could not be used. Try again.");
      } finally {
        b.removeAttribute("aria-busy");
      }
    });
  }
}

if (typeof document !== "undefined") {
  init();
  document.addEventListener("htmx:afterSwap", (e) => init(e.target));
}
