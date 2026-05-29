import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { GroupedSection } from "../components/GroupedSection";
import { Toggle } from "../components/Toggle";
import {
  CaConfig,
  DEFAULT_CONFIG,
  GenerateResult,
  HashAlgorithm,
  KeyType,
} from "../types/ca-config";

interface Props {
  onSuccess: (result: GenerateResult) => void;
  opensslVersion: string;
}

export function SetupScreen({ onSuccess, opensslVersion }: Props) {
  const [domain, setDomain] = useState("");
  const [outputDir, setOutputDir] = useState("");
  const [expertMode, setExpertMode] = useState(false);
  const [keyType, setKeyType] = useState<KeyType>(DEFAULT_CONFIG.keyType);
  const [caDays, setCaDays] = useState(DEFAULT_CONFIG.caDays);
  const [serverDays, setServerDays] = useState(DEFAULT_CONFIG.serverDays);
  const [caPassphrase, setCaPassphrase] = useState("");
  const [serverPassphrase, setServerPassphrase] = useState("");
  const [hash, setHash] = useState<HashAlgorithm>(DEFAULT_CONFIG.hash);
  const [exportPkcs12, setExportPkcs12] = useState(DEFAULT_CONFIG.exportPkcs12);
  const [pkcs12Password, setPkcs12Password] = useState("");
  const [caOrg, setCaOrg] = useState("");
  const [caCn, setCaCn] = useState("");
  const [extraSans, setExtraSans] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  async function pickFolder() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "Ausgabeordner wählen (muss leer sein)",
    });
    if (selected && typeof selected === "string") {
      setOutputDir(selected);
    }
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    if (!domain.trim()) {
      setError("Bitte eine Domain eingeben.");
      return;
    }
    if (!outputDir) {
      setError("Bitte einen Ausgabeordner wählen.");
      return;
    }

    const config: CaConfig = {
      domain: domain.trim().toLowerCase(),
      outputDir,
      expertMode,
      keyType: expertMode ? keyType : DEFAULT_CONFIG.keyType,
      caDays: expertMode ? caDays : DEFAULT_CONFIG.caDays,
      serverDays: expertMode ? serverDays : DEFAULT_CONFIG.serverDays,
      hash: expertMode ? hash : DEFAULT_CONFIG.hash,
      exportPkcs12: expertMode ? exportPkcs12 : DEFAULT_CONFIG.exportPkcs12,
      caPassphrase: expertMode && caPassphrase ? caPassphrase : undefined,
      serverPassphrase:
        expertMode && serverPassphrase ? serverPassphrase : undefined,
      pkcs12Password:
        expertMode && pkcs12Password ? pkcs12Password : undefined,
      caOrg: expertMode && caOrg ? caOrg : undefined,
      caCn: expertMode && caCn ? caCn : undefined,
      extraSans: expertMode && extraSans ? extraSans : undefined,
    };

    setLoading(true);
    try {
      const result = await invoke<GenerateResult>("generate_ca", { config });
      onSuccess(result);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  const previewDomain = domain.trim() || "domain";

  return (
    <form className="app-shell" onSubmit={handleSubmit}>
      <header className="app-toolbar">
        <h1 className="toolbar-title">Self-Signed CA</h1>
        <p className="toolbar-subtitle">
          Root-CA und Wildcard-Zertifikat für lokale Entwicklung
        </p>
        <p className="toolbar-meta">{opensslVersion}</p>
      </header>

      <div className="app-scroll">
        <div className="banner banner--warning" role="status">
          <span className="banner-icon" aria-hidden>
            ⚠️
          </span>
          <div>
            <strong>Nur für lokale Entwicklung.</strong> Standard-Einstellungen
            sind absichtlich einfach und unsicher — keine Passphrasen, lange
            Gültigkeit.
          </div>
        </div>

        <GroupedSection
          title="Domain"
          footer={`Erzeugt Zertifikate für *.${previewDomain} und ${previewDomain}`}
        >
          <div className="form-row form-row--stacked">
            <label htmlFor="domain" className="row-label">
              Basis-Domain
            </label>
            <input
              id="domain"
              className="row-field"
              type="text"
              value={domain}
              onChange={(e) => setDomain(e.target.value)}
              placeholder="dev.local"
              required
              autoComplete="off"
              spellCheck={false}
            />
          </div>
        </GroupedSection>

        <GroupedSection
          title="Ausgabe"
          footer="Der gewählte Ordner muss leer sein."
        >
          <div className="form-row">
            <input
              className="row-field row-field--mono"
              type="text"
              value={outputDir}
              readOnly
              placeholder="Ordner auswählen…"
              aria-label="Ausgabeordner"
            />
            <button type="button" className="btn" onClick={pickFolder}>
              Auswählen…
            </button>
          </div>
        </GroupedSection>

        <GroupedSection title="Optionen">
          <Toggle
            id="expert-mode"
            checked={expertMode}
            onChange={setExpertMode}
            label="Expertenmodus"
            description="Schlüssel, Gültigkeit, Hash, Passphrasen, SAN"
          />
        </GroupedSection>

        {expertMode && (
          <GroupedSection title="Erweitert">
            <div className="form-row">
              <span className="row-label">Schlüsseltyp</span>
              <select
                className="row-field"
                value={keyType}
                onChange={(e) => setKeyType(e.target.value as KeyType)}
                aria-label="Schlüsseltyp"
              >
                <option value="rsa2048">RSA 2048</option>
                <option value="rsa4096">RSA 4096</option>
                <option value="ecp256">EC P-256</option>
                <option value="ecp384">EC P-384</option>
              </select>
            </div>

            <div className="grid-2">
              <div className="form-row form-row--stacked">
                <label htmlFor="ca-days" className="row-label">
                  CA-Gültigkeit
                </label>
                <input
                  id="ca-days"
                  className="row-field"
                  type="number"
                  min={1}
                  max={36500}
                  value={caDays}
                  onChange={(e) => setCaDays(Number(e.target.value))}
                />
              </div>
              <div className="form-row form-row--stacked">
                <label htmlFor="server-days" className="row-label">
                  Server-Gültigkeit
                </label>
                <input
                  id="server-days"
                  className="row-field"
                  type="number"
                  min={1}
                  max={825}
                  value={serverDays}
                  onChange={(e) => setServerDays(Number(e.target.value))}
                />
              </div>
            </div>

            <div className="form-row">
              <span className="row-label">Signatur-Hash</span>
              <select
                className="row-field"
                value={hash}
                onChange={(e) => setHash(e.target.value as HashAlgorithm)}
                aria-label="Signatur-Hash"
              >
                <option value="sha256">SHA-256</option>
                <option value="sha384">SHA-384</option>
                <option value="sha512">SHA-512</option>
                <option value="sha1">SHA-1 (unsicher)</option>
              </select>
            </div>

            <div className="form-row form-row--stacked">
              <label htmlFor="ca-pass" className="row-label">
                CA-Passphrase
              </label>
              <input
                id="ca-pass"
                className="row-field"
                type="password"
                value={caPassphrase}
                onChange={(e) => setCaPassphrase(e.target.value)}
                placeholder="Optional"
                autoComplete="new-password"
              />
            </div>

            <div className="form-row form-row--stacked">
              <label htmlFor="server-pass" className="row-label">
                Server-Key-Passphrase
              </label>
              <input
                id="server-pass"
                className="row-field"
                type="password"
                value={serverPassphrase}
                onChange={(e) => setServerPassphrase(e.target.value)}
                placeholder="Optional"
                autoComplete="new-password"
              />
            </div>

            <Toggle
              id="export-p12"
              checked={exportPkcs12}
              onChange={setExportPkcs12}
              label="PKCS#12 exportieren"
              description="wildcard.p12"
            />

            {exportPkcs12 && (
              <div className="form-row form-row--stacked">
                <label htmlFor="p12-pass" className="row-label">
                  PKCS#12-Passwort
                </label>
                <input
                  id="p12-pass"
                  className="row-field"
                  type="password"
                  value={pkcs12Password}
                  onChange={(e) => setPkcs12Password(e.target.value)}
                  placeholder="Leer = changeit"
                  autoComplete="new-password"
                />
              </div>
            )}

            <div className="form-row form-row--stacked">
              <label htmlFor="ca-org" className="row-label">
                CA Organisation (O)
              </label>
              <input
                id="ca-org"
                className="row-field"
                type="text"
                value={caOrg}
                onChange={(e) => setCaOrg(e.target.value)}
                placeholder="Local Dev"
              />
            </div>

            <div className="form-row form-row--stacked">
              <label htmlFor="ca-cn" className="row-label">
                CA Common Name (CN)
              </label>
              <input
                id="ca-cn"
                className="row-field"
                type="text"
                value={caCn}
                onChange={(e) => setCaCn(e.target.value)}
                placeholder="dev.local Local Root CA"
              />
            </div>

            <div className="form-row form-row--stacked">
              <label htmlFor="extra-san" className="row-label">
                Zusätzliche SAN
              </label>
              <input
                id="extra-san"
                className="row-field"
                type="text"
                value={extraSans}
                onChange={(e) => setExtraSans(e.target.value)}
                placeholder="api.dev.local"
              />
            </div>
          </GroupedSection>
        )}

        {error && (
          <div className="banner banner--error" role="alert">
            <span className="banner-icon" aria-hidden>
              ✕
            </span>
            <div>{error}</div>
          </div>
        )}
      </div>

      <footer className="app-footer">
        <button
          type="submit"
          className={`btn btn--primary${loading ? " loading" : ""}`}
          disabled={loading}
        >
          {loading ? "Wird erzeugt…" : "Zertifikate erzeugen"}
        </button>
      </footer>
    </form>
  );
}
