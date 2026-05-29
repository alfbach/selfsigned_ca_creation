import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { SetupScreen } from "./screens/SetupScreen";
import { ResultScreen } from "./screens/ResultScreen";
import { GenerateResult, OpenSslInfo } from "./types/ca-config";
import "./App.css";

function App() {
  const [opensslInfo, setOpensslInfo] = useState<string>("…");
  const [opensslError, setOpensslError] = useState("");
  const [result, setResult] = useState<GenerateResult | null>(null);

  useEffect(() => {
    invoke<OpenSslInfo>("check_openssl")
      .then((info) => setOpensslInfo(`${info.version} · ${info.path}`))
      .catch((err) => setOpensslError(String(err)));
  }, []);

  if (opensslError) {
    return (
      <div className="app-shell">
        <header className="app-toolbar">
          <h1 className="toolbar-title">Self-Signed CA</h1>
        </header>
        <div className="app-scroll">
          <div className="banner banner--error" role="alert">
            <span className="banner-icon" aria-hidden>
              ✕
            </span>
            <div>
              <strong>OpenSSL nicht verfügbar</strong>
              <p style={{ margin: "6px 0 0" }}>{opensslError}</p>
              <p style={{ margin: "8px 0 0" }}>
                Installation: <code>brew install openssl</code>
              </p>
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (result) {
    return <ResultScreen result={result} onBack={() => setResult(null)} />;
  }

  return (
    <SetupScreen
      opensslVersion={opensslInfo}
      onSuccess={(r) => setResult(r)}
    />
  );
}

export default App;
