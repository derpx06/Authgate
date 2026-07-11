const video = document.getElementById("camera");
const canvas = document.getElementById("captureCanvas");
const logBox = document.getElementById("log");
const identityInput = document.getElementById("identity");
const challengeKind = document.getElementById("challengeKind");
const requireDepth = document.getElementById("requireDepth");
const engineStatus = document.getElementById("engineStatus");
let lastFrame = null;
let depthOverride = false;

function log(message, data = null) {
  const time = new Date().toLocaleTimeString();
  const suffix = data ? `\n${JSON.stringify(data, null, 2)}` : "";
  logBox.textContent = `[${time}] ${message}${suffix}\n\n${logBox.textContent}`.slice(0, 5000);
}

async function api(path, options = {}) {
  const response = await fetch(path, {
    headers: { "Content-Type": "application/json", ...(options.headers || {}) },
    ...options,
  });
  const data = await response.json();
  if (!response.ok) {
    throw new Error(data.detail || response.statusText);
  }
  return data;
}

async function refreshHealth() {
  const health = await api("/api/health");
  engineStatus.textContent = `${health.engine} · ${health.identities}`;
}

async function refreshIdentities() {
  const list = await api("/api/identities");
  const node = document.getElementById("identityList");
  node.innerHTML = "";
  for (const item of list) {
    const li = document.createElement("li");
    li.innerHTML = `<span>${item.identity}</span><button data-id="${item.identity}">Delete</button>`;
    li.querySelector("button").addEventListener("click", async () => {
      await fetch(`/api/identities/${encodeURIComponent(item.identity)}`, { method: "DELETE" });
      await refreshIdentities();
      await refreshHealth();
    });
    node.appendChild(li);
  }
}

async function startCamera() {
  const stream = await navigator.mediaDevices.getUserMedia({
    video: { width: { ideal: 1280 }, height: { ideal: 720 }, facingMode: "user" },
    audio: false,
  });
  video.srcObject = stream;
  log("camera started");
}

function captureFrame() {
  if (!video.videoWidth) {
    throw new Error("camera is not ready");
  }
  canvas.width = video.videoWidth;
  canvas.height = video.videoHeight;
  const context = canvas.getContext("2d");
  context.drawImage(video, 0, 0, canvas.width, canvas.height);
  lastFrame = canvas.toDataURL("image/jpeg", 0.92);
  log("frame captured");
  return lastFrame;
}

function currentIdentity() {
  const identity = identityInput.value.trim();
  if (!identity) {
    throw new Error("identity is required");
  }
  return identity;
}

async function enrollFromCamera() {
  const data = await api("/api/enroll", {
    method: "POST",
    body: JSON.stringify({ identity: currentIdentity(), image: captureFrame(), source: "camera" }),
  });
  log("enrolled", data);
  await refreshIdentities();
  await refreshHealth();
}

async function verifyFromCamera() {
  const data = await api("/api/verify", {
    method: "POST",
    body: JSON.stringify({ identity: currentIdentity(), image: captureFrame() }),
  });
  log(data.matched ? "matched" : "not matched", data);
}

async function enrollUpload(file) {
  const reader = new FileReader();
  reader.onload = async () => {
    try {
      const data = await api("/api/enroll", {
        method: "POST",
        body: JSON.stringify({ identity: currentIdentity(), image: reader.result, source: "upload" }),
      });
      log("image enrolled", data);
      await refreshIdentities();
      await refreshHealth();
    } catch (error) {
      log(error.message);
    }
  };
  reader.readAsDataURL(file);
}

async function newChallenge() {
  const data = await api("/api/challenge/new", { method: "POST", body: "{}" });
  challengeKind.textContent = data.kind;
  depthOverride = false;
  log("challenge ready", data);
}

async function runChallenge() {
  const data = await api("/api/challenge/evaluate", {
    method: "POST",
    body: JSON.stringify({
      image: captureFrame(),
      kind: challengeKind.textContent,
      require_depth: requireDepth.checked,
      depth_ok: requireDepth.checked ? depthOverride : null,
    }),
  });
  log(data.passed ? "challenge passed" : "challenge failed", data);
}

document.getElementById("startCamera").addEventListener("click", () => startCamera().catch((error) => log(error.message)));
document.getElementById("captureFrame").addEventListener("click", () => {
  try {
    captureFrame();
  } catch (error) {
    log(error.message);
  }
});
document.getElementById("enrollCamera").addEventListener("click", () => enrollFromCamera().catch((error) => log(error.message)));
document.getElementById("verifyCamera").addEventListener("click", () => verifyFromCamera().catch((error) => log(error.message)));
document.getElementById("newChallenge").addEventListener("click", () => newChallenge().catch((error) => log(error.message)));
document.getElementById("runChallenge").addEventListener("click", () => runChallenge().catch((error) => log(error.message)));
document.getElementById("depthOk").addEventListener("click", () => {
  depthOverride = true;
  log("depth marked ok");
});
document.getElementById("imageUpload").addEventListener("change", (event) => {
  const file = event.target.files[0];
  if (file) enrollUpload(file);
});

refreshHealth().then(refreshIdentities).catch((error) => log(error.message));
