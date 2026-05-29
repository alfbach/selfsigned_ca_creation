import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { SegmentedControl } from "../components/SegmentedControl";
import { GroupedSection } from "../components/GroupedSection";
import { GenerateResult } from "../types/ca-config";

interface Props {
  result: GenerateResult;
  onBack: () => void;
}

type Tab = "overview" | "browser" | "nginx" | "apache" | "caddy";

const TAB_OPTIONS: { id: Tab; label: string }[] = [
  { id: "overview", label: "Übersicht" },
  { id: "browser", label: "Browser" },
  { id: "nginx", label: "Nginx" },
  { id: "apache", label: "Apache" },
  { id: "caddy", label: "Caddy" },
];

export function ResultScreen({ result, onBack }: Props) {
  const [tab, setTab] = useState<Tab>("overview");
  const [copied, setCopied] = useState(false);

  const rootCaPath = `${result.outputDir}/ca/root-ca.crt`;

  async function openFolder() {
    await invoke("open_in_finder", { path: result.outputDir });
  }

  async function copyRootCaPath() {
    await navigator.clipboard.writeText(rootCaPath);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  }

  return (
    <div className="app-shell">
      <header className="app-toolbar app-toolbar--compact">
        <h1 className="toolbar-title">Zertifikate erstellt</h1>
        <p className="toolbar-subtitle">{result.domain}</p>
      </header>

      <div className="app-scroll">
        <div className="banner banner--success" role="status">
          <span className="banner-icon" aria-hidden>
            ✓
          </span>
          <div>Alle Dateien wurden erfolgreich erzeugt.</div>
        </div>

        <GroupedSection title="Details">
          <div className="info-card">
            <div className="info-row">
              <span className="info-key">Root-CA</span>
              <span className="info-value">{result.caNotAfter}</span>
            </div>
            <div className="info-row">
              <span className="info-key">Wildcard</span>
              <span className="info-value">{result.serverNotAfter}</span>
            </div>
            <div className="info-row">
              <span className="info-key">Ordner</span>
              <span className="info-value">{result.outputDir}</span>
            </div>
          </div>
        </GroupedSection>

        <div className="btn-row">
          <button type="button" className="btn" onClick={openFolder}>
            Im Finder öffnen
          </button>
          <button type="button" className="btn" onClick={copyRootCaPath}>
            {copied ? "Kopiert" : "Root-CA-Pfad"}
          </button>
          <button type="button" className="btn btn--borderless" onClick={onBack}>
            Neu erstellen
          </button>
        </div>

        <GroupedSection title="Erzeugte Dateien">
          <ul className="file-list">
            {result.files.map((f) => (
              <li key={f}>{f}</li>
            ))}
          </ul>
        </GroupedSection>

        <SegmentedControl
          options={TAB_OPTIONS}
          value={tab}
          onChange={setTab}
        />

        <div className="panel">
          {tab === "overview" && (
            <>
              <h3>Nächste Schritte</h3>
              <ol>
                <li>
                  Root-CA <code>ca/root-ca.crt</code> importieren (Tab
                  „Browser“).
                </li>
                <li>
                  Webserver mit <code>server/fullchain.pem</code> und{" "}
                  <code>server/wildcard.key</code> einrichten.
                </li>
                <li>
                  <code>/etc/hosts</code> für die Domain konfigurieren.
                </li>
              </ol>
            </>
          )}

          {tab === "browser" && (
            <>
              <h3>macOS — Safari, Chrome, Edge</h3>
              <ol>
                <li>
                  Doppelklick auf <code>{rootCaPath}</code>
                </li>
                <li>Schlüsselbundverwaltung öffnet sich</li>
                <li>Zertifikat → „Immer vertrauen“</li>
              </ol>
              <h3>Firefox</h3>
              <ol>
                <li>Einstellungen → Datenschutz & Sicherheit</li>
                <li>Zertifikate → Zertifizierungsstellen → Importieren</li>
                <li>
                  <code>ca/root-ca.crt</code> wählen
                </li>
              </ol>
            </>
          )}

          {tab === "nginx" && (
            <pre className="code-block">{`server {
    listen 443 ssl;
    server_name *.${result.domain} ${result.domain};

    ssl_certificate     ${result.outputDir}/server/fullchain.pem;
    ssl_certificate_key ${result.outputDir}/server/wildcard.key;
}`}</pre>
          )}

          {tab === "apache" && (
            <pre className="code-block">{`<VirtualHost *:443>
    ServerName ${result.domain}
    ServerAlias *.${result.domain}

    SSLEngine on
    SSLCertificateFile ${result.outputDir}/server/wildcard.crt
    SSLCertificateKeyFile ${result.outputDir}/server/wildcard.key
    SSLCertificateChainFile ${result.outputDir}/ca/root-ca.crt
</VirtualHost>`}</pre>
          )}

          {tab === "caddy" && (
            <pre className="code-block">{`${result.domain}, *.${result.domain} {
    tls ${result.outputDir}/server/wildcard.crt ${result.outputDir}/server/wildcard.key
}`}</pre>
          )}
        </div>
      </div>
    </div>
  );
}
