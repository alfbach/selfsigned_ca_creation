use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CaConfig {
    pub domain: String,
    pub output_dir: String,
    #[allow(dead_code)]
    pub expert_mode: bool,
    pub key_type: String,
    pub ca_days: u32,
    pub server_days: u32,
    #[serde(default)]
    pub ca_passphrase: Option<String>,
    #[serde(default)]
    pub server_passphrase: Option<String>,
    pub hash: String,
    #[serde(default)]
    pub export_pkcs12: bool,
    #[serde(default)]
    pub pkcs12_password: Option<String>,
    #[serde(default)]
    pub ca_org: Option<String>,
    #[serde(default)]
    pub ca_cn: Option<String>,
    #[serde(default)]
    pub extra_sans: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateResult {
    pub output_dir: String,
    pub domain: String,
    pub ca_not_after: String,
    pub server_not_after: String,
    pub files: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenSslInfo {
    pub version: String,
    pub path: String,
}

pub fn check_openssl() -> Result<OpenSslInfo, String> {
    let openssl = find_openssl()?;
    let output = run_cmd(&openssl, &["version"])?;
    Ok(OpenSslInfo {
        version: output.trim().to_string(),
        path: openssl,
    })
}

pub fn generate(config: &CaConfig) -> Result<GenerateResult, String> {
    let domain = config.domain.trim().to_lowercase();
    validate_domain(&domain)?;

    let output_dir = PathBuf::from(&config.output_dir);
    if !output_dir.is_absolute() {
        return Err("Ausgabeordner muss ein absoluter Pfad sein.".into());
    }
    if output_dir.exists() {
        let mut entries = fs::read_dir(&output_dir)
            .map_err(|e| format!("Ausgabeordner nicht lesbar: {e}"))?;
        if entries.next().is_some() {
            return Err(
                "Ausgabeordner ist nicht leer. Bitte einen leeren Ordner wählen.".into(),
            );
        }
    }

    let openssl = find_openssl()?;
    let hash_flag = hash_to_flag(&config.hash)?;

    let ca_dir = output_dir.join("ca");
    let server_dir = output_dir.join("server");
    let export_dir = output_dir.join("export");
    fs::create_dir_all(&ca_dir).map_err(|e| format!("Ordner ca/ konnte nicht erstellt werden: {e}"))?;
    fs::create_dir_all(&server_dir)
        .map_err(|e| format!("Ordner server/ konnte nicht erstellt werden: {e}"))?;
    fs::create_dir_all(&export_dir)
        .map_err(|e| format!("Ordner export/ konnte nicht erstellt werden: {e}"))?;

    let ca_key = ca_dir.join("root-ca.key");
    let ca_crt = ca_dir.join("root-ca.crt");
    let server_key = server_dir.join("wildcard.key");
    let server_csr = server_dir.join("wildcard.csr");
    let server_crt = server_dir.join("wildcard.crt");
    let fullchain = server_dir.join("fullchain.pem");
    let cnf_path = server_dir.join("openssl.cnf");

    let ca_cn = config
        .ca_cn
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{domain} Local Root CA"));
    let ca_org = config
        .ca_org
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Local Dev".to_string());
    let ca_subject = format!("/CN={ca_cn}/O={ca_org}/C=DE");

    generate_private_key(
        &openssl,
        &ca_key,
        &config.key_type,
        config.ca_passphrase.as_deref(),
    )?;

    let mut ca_req_args = vec![
        "req".to_string(),
        "-x509".to_string(),
        "-new".to_string(),
        "-key".to_string(),
        path_str(&ca_key)?,
        hash_flag.clone(),
        "-days".to_string(),
        config.ca_days.to_string(),
        "-out".to_string(),
        path_str(&ca_crt)?,
        "-subj".to_string(),
        ca_subject,
    ];
    if config.ca_passphrase.as_deref().unwrap_or("").is_empty() {
        ca_req_args.push("-nodes".to_string());
    } else {
        ca_req_args.push("-passin".to_string());
        ca_req_args.push(format!("pass:{}", config.ca_passphrase.as_ref().unwrap()));
    }
    run_cmd_ok(&openssl, &string_args(&ca_req_args))?;

    generate_private_key(
        &openssl,
        &server_key,
        &config.key_type,
        config.server_passphrase.as_deref(),
    )?;

    let san_list = build_san_list(&domain, config.extra_sans.as_deref());
    write_server_cnf(&cnf_path, &san_list)?;

    let server_cn = format!("*.{domain}");
    let server_subject = format!("/CN={server_cn}");

    let mut csr_args = vec![
        "req".to_string(),
        "-new".to_string(),
        "-key".to_string(),
        path_str(&server_key)?,
        "-out".to_string(),
        path_str(&server_csr)?,
        "-subj".to_string(),
        server_subject,
    ];
    if let Some(pass) = config.server_passphrase.as_deref().filter(|p| !p.is_empty()) {
        csr_args.push("-passin".to_string());
        csr_args.push(format!("pass:{pass}"));
    }
    run_cmd_ok(&openssl, &string_args(&csr_args))?;

    let mut sign_args = vec![
        "x509".to_string(),
        "-req".to_string(),
        "-in".to_string(),
        path_str(&server_csr)?,
        "-CA".to_string(),
        path_str(&ca_crt)?,
        "-CAkey".to_string(),
        path_str(&ca_key)?,
        "-CAcreateserial".to_string(),
        "-out".to_string(),
        path_str(&server_crt)?,
        "-days".to_string(),
        config.server_days.to_string(),
        hash_flag,
        "-extfile".to_string(),
        path_str(&cnf_path)?,
        "-extensions".to_string(),
        "v3_req".to_string(),
    ];
    if let Some(pass) = config.ca_passphrase.as_deref().filter(|p| !p.is_empty()) {
        sign_args.push("-passin".to_string());
        sign_args.push(format!("pass:{pass}"));
    }
    run_cmd_ok(&openssl, &string_args(&sign_args))?;

    let ca_pem = fs::read_to_string(&ca_crt).map_err(|e| e.to_string())?;
    let server_pem = fs::read_to_string(&server_crt).map_err(|e| e.to_string())?;
    fs::write(&fullchain, format!("{server_pem}{ca_pem}")).map_err(|e| e.to_string())?;

    let der_path = export_dir.join("root-ca.der");
    run_cmd_ok(
        &openssl,
        &[
            "x509",
            "-in",
            &path_str(&ca_crt)?,
            "-outform",
            "der",
            "-out",
            &path_str(&der_path)?,
        ],
    )?;

    let mut files = vec![
        rel_path(&output_dir, &ca_key),
        rel_path(&output_dir, &ca_crt),
        rel_path(&output_dir, &server_key),
        rel_path(&output_dir, &server_crt),
        rel_path(&output_dir, &fullchain),
        rel_path(&output_dir, &der_path),
    ];

    if config.export_pkcs12 {
        let p12_path = export_dir.join("wildcard.p12");
        let p12_pass = config
            .pkcs12_password
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "changeit".to_string());
        let mut p12_args = vec![
            "pkcs12".to_string(),
            "-export".to_string(),
            "-inkey".to_string(),
            path_str(&server_key)?,
            "-in".to_string(),
            path_str(&server_crt)?,
            "-certfile".to_string(),
            path_str(&ca_crt)?,
            "-out".to_string(),
            path_str(&p12_path)?,
            "-passout".to_string(),
            format!("pass:{p12_pass}"),
        ];
        if let Some(pass) = config.server_passphrase.as_deref().filter(|p| !p.is_empty()) {
            p12_args.push("-passin".to_string());
            p12_args.push(format!("pass:{pass}"));
        }
        run_cmd_ok(&openssl, &string_args(&p12_args))?;
        files.push(rel_path(&output_dir, &p12_path));
    }

    let readme_path = output_dir.join("README.txt");
    write_readme(&readme_path, &domain, config.export_pkcs12)?;
    files.push(rel_path(&output_dir, &readme_path));

    let ca_not_after = cert_end_date(&openssl, &ca_crt)?;
    let server_not_after = cert_end_date(&openssl, &server_crt)?;

    Ok(GenerateResult {
        output_dir: output_dir.to_string_lossy().to_string(),
        domain,
        ca_not_after,
        server_not_after,
        files,
    })
}

fn find_openssl() -> Result<String, String> {
    for candidate in [
        "/opt/homebrew/bin/openssl",
        "/usr/local/bin/openssl",
        "openssl",
    ] {
        let ok = Command::new(candidate)
            .arg("version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok {
            if candidate == "openssl" {
                let which = Command::new("which")
                    .arg("openssl")
                    .output()
                    .ok()
                    .and_then(|o| {
                        if o.status.success() {
                            Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
                        } else {
                            None
                        }
                    });
                return which.ok_or_else(|| "OpenSSL nicht im PATH gefunden.".to_string());
            }
            return Ok(candidate.to_string());
        }
    }
    Err("OpenSSL nicht gefunden. Bitte mit Homebrew installieren: brew install openssl".into())
}

fn validate_domain(domain: &str) -> Result<(), String> {
    if domain.is_empty() {
        return Err("Domain darf nicht leer sein.".into());
    }
    if domain.contains('*') || domain.contains('/') || domain.contains(' ') {
        return Err("Ungültige Domain: keine Wildcards oder Sonderzeichen.".into());
    }
    if domain.len() > 253 {
        return Err("Domain ist zu lang.".into());
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return Err("Domain braucht mindestens zwei Labels (z. B. dev.local).".into());
    }
    for label in labels {
        if label.is_empty() || label.len() > 63 {
            return Err(format!("Ungültiges Label: {label}"));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(format!("Label darf nicht mit '-' beginnen/enden: {label}"));
        }
        if !label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(format!("Ungültige Zeichen in Label: {label}"));
        }
    }
    Ok(())
}

fn hash_to_flag(hash: &str) -> Result<String, String> {
    match hash.to_lowercase().as_str() {
        "sha256" => Ok("-sha256".to_string()),
        "sha384" => Ok("-sha384".to_string()),
        "sha512" => Ok("-sha512".to_string()),
        "sha1" => Ok("-sha1".to_string()),
        other => Err(format!("Unbekannter Hash-Algorithmus: {other}")),
    }
}

fn generate_private_key(
    openssl: &str,
    path: &Path,
    key_type: &str,
    passphrase: Option<&str>,
) -> Result<(), String> {
    let path_s = path_str(path)?;
    let encrypted = passphrase.filter(|p| !p.is_empty());
    match key_type {
        "rsa2048" => run_genrsa(openssl, &path_s, 2048, encrypted),
        "rsa4096" => run_genrsa(openssl, &path_s, 4096, encrypted),
        "ecp256" => generate_ec_key(openssl, path, "prime256v1", encrypted),
        "ecp384" => generate_ec_key(openssl, path, "secp384r1", encrypted),
        other => Err(format!("Unbekannter Schlüsseltyp: {other}")),
    }
}

fn run_genrsa(
    openssl: &str,
    path: &str,
    bits: u32,
    passphrase: Option<&str>,
) -> Result<(), String> {
    let bits_s = bits.to_string();
    let mut args: Vec<String> = vec![
        "genrsa".into(),
        "-out".into(),
        path.into(),
        bits_s,
    ];
    if let Some(pass) = passphrase {
        args.insert(1, "-aes256".into());
        args.push("-passout".into());
        args.push(format!("pass:{pass}"));
    }
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_cmd_ok(openssl, &arg_refs)
}

fn generate_ec_key(
    openssl: &str,
    path: &Path,
    curve: &str,
    passphrase: Option<&str>,
) -> Result<(), String> {
    let tmp = path.with_extension("tmp.key");
    run_cmd_ok(
        openssl,
        &[
            "ecparam",
            "-genkey",
            "-name",
            curve,
            "-out",
            &path_str(&tmp)?,
        ],
    )?;
    if let Some(pass) = passphrase {
        run_cmd_ok(
            openssl,
            &[
                "ec",
                "-in",
                &path_str(&tmp)?,
                "-out",
                &path_str(path)?,
                "-aes256",
                "-passout",
                &format!("pass:{pass}"),
            ],
        )?;
        let _ = fs::remove_file(&tmp);
    } else {
        fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn build_san_list(domain: &str, extra: Option<&str>) -> Vec<String> {
    let mut sans = vec![
        format!("*.{domain}"),
        domain.to_string(),
    ];
    if let Some(extra) = extra {
        for entry in extra.split(',') {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            let value = entry.strip_prefix("DNS:").unwrap_or(entry);
            sans.push(value.to_string());
        }
    }
    sans
}

fn write_server_cnf(path: &Path, sans: &[String]) -> Result<(), String> {
    let mut alt_lines = String::new();
    for (i, san) in sans.iter().enumerate() {
        alt_lines.push_str(&format!("DNS.{} = {san}\n", i + 1));
    }
    let content = format!(
        r#"[req]
distinguished_name = req_distinguished_name
req_extensions = v3_req
prompt = no

[req_distinguished_name]

[v3_req]
basicConstraints = CA:FALSE
keyUsage = digitalSignature, keyEncipherment
extendedKeyUsage = serverAuth
subjectAltName = @alt_names

[alt_names]
{alt_lines}"#
    );
    fs::write(path, content).map_err(|e| e.to_string())
}

fn write_readme(path: &Path, domain: &str, has_p12: bool) -> Result<(), String> {
    let p12_note = if has_p12 {
        "\n- export/wildcard.p12 — PKCS#12 (Standard-Passwort: changeit)\n"
    } else {
        ""
    };
    let content = format!(
        r#"Lokale Zertifikate für {domain}
================================

Dateien:
- ca/root-ca.crt — Root-CA (in Browser/OS importieren)
- ca/root-ca.key — Private Key der CA (geheim halten!)
- server/wildcard.crt — Server-Zertifikat (*.{domain})
- server/wildcard.key — Private Key des Servers
- server/fullchain.pem — Zertifikat + CA-Kette (für Nginx/Caddy)
- export/root-ca.der — CA im DER-Format{p12_note}

Browser-Import (macOS):
1. Doppelklick auf ca/root-ca.crt
2. Schlüsselbundverwaltung → Zertifikat → „Immer vertrauen“

Firefox:
Einstellungen → Datenschutz & Sicherheit → Zertifikate → Zertifikate anzeigen
→ Zertifizierungsstellen → Importieren → ca/root-ca.crt

Nginx:
  ssl_certificate     /pfad/zu/server/fullchain.pem;
  ssl_certificate_key /pfad/zu/server/wildcard.key;

Apache:
  SSLCertificateFile /pfad/zu/server/wildcard.crt
  SSLCertificateKeyFile /pfad/zu/server/wildcard.key
  SSLCertificateChainFile /pfad/zu/ca/root-ca.crt

Caddy:
  tls /pfad/zu/server/wildcard.crt /pfad/zu/server/wildcard.key

Nur für lokale Entwicklung verwenden!
"#
    );
    fs::write(path, content).map_err(|e| e.to_string())
}

fn cert_end_date(openssl: &str, cert: &Path) -> Result<String, String> {
    let out = run_cmd(openssl, &["x509", "-in", &path_str(cert)?, "-noout", "-enddate"])?;
    Ok(out.trim().replace("notAfter=", "Ablauf: "))
}

fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("OpenSSL konnte nicht gestartet werden: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        Err(format!(
            "OpenSSL-Fehler ({} {}):\n{stderr}{stdout}",
            program,
            args.join(" ")
        ))
    }
}

fn run_cmd_ok(program: &str, args: &[&str]) -> Result<(), String> {
    run_cmd(program, args).map(|_| ())
}

fn path_str(path: &Path) -> Result<String, String> {
    path.to_str()
        .map(|s| s.to_string())
        .ok_or_else(|| format!("Ungültiger Pfad: {}", path.display()))
}

fn string_args(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

fn rel_path(base: &Path, file: &Path) -> String {
    file.strip_prefix(base)
        .unwrap_or(file)
        .to_string_lossy()
        .to_string()
}
