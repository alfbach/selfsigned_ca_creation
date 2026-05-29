Lokale Zertifikate für alfslab.com
================================

Dateien:
- ca/root-ca.crt — Root-CA (in Browser/OS importieren)
- ca/root-ca.key — Private Key der CA (geheim halten!)
- server/wildcard.crt — Server-Zertifikat (*.alfslab.com)
- server/wildcard.key — Private Key des Servers
- server/fullchain.pem — Zertifikat + CA-Kette (für Nginx/Caddy)
- export/root-ca.der — CA im DER-Format
- export/wildcard.p12 — PKCS#12 (Standard-Passwort: changeit)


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
