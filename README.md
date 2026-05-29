# Self-Signed CA

A local desktop application (Tauri + React) that uses OpenSSL to generate a **root CA** and a **wildcard server certificate** (`*.domain` and `domain`) for local development.

> **Warning:** Default settings are intentionally simple and insecure. Use this tool only in trusted local development environments.

## Quick Start

```bash
chmod +x autorun.sh
./autorun.sh
```

The script checks and installs prerequisites (Homebrew, OpenSSL, Node.js, Rust) and starts the app in development mode.

Release build:

```bash
./autorun.sh --build
```

## Manual Installation

### Requirements

- macOS with Xcode Command Line Tools
- [Homebrew](https://brew.sh)
- `openssl`, `node`, and `rust` (`brew install openssl node rust`)

### Run

```bash
npm install
npm run tauri dev
```

## Usage

1. Enter a **base domain** (e.g. `dev.local`) — at least two labels required.
2. Choose an **empty output directory**.
3. Click **Generate certificates** — default options are minimal and not hardened.
4. Optionally enable **Expert mode** for key type, validity, hash algorithm, passphrases, and additional SANs.

### Generated Files

```
<output>/
  ca/root-ca.crt       ← import into browser / OS trust store
  ca/root-ca.key
  server/wildcard.crt
  server/wildcard.key
  server/fullchain.pem
  export/root-ca.der
  export/wildcard.p12  ← PKCS#12 (default password: changeit)
  README.txt
```

## Verification

```bash
openssl verify -CAfile <output>/ca/root-ca.crt <output>/server/wildcard.crt
```

Expected output: `OK`

## Security

- Intended for **local development only**.
- Private keys are written only to the output folder you select; the app does not persist secrets elsewhere.
- You are responsible for protecting generated keys and removing trust anchors when no longer needed.

## Disclaimer

THIS SOFTWARE IS PROVIDED **“AS IS”**, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, AND NON-INFRINGEMENT.

IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES, OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT, OR OTHERWISE, ARISING FROM, OUT OF, OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE, INCLUDING BUT NOT LIMITED TO:

- Misconfigured or compromised TLS in production or shared environments  
- Loss of data, service interruption, or security incidents  
- Browser or operating system trust store changes  
- Incorrect certificate usage, expiry, or revocation handling  

You use this software and any certificates it generates **at your own risk**. The authors do not provide security, legal, or compliance advice. Do not use self-signed certificates from this tool for production systems accessible by untrusted users unless you fully understand the implications.

## License

This project is licensed under the **GNU General Public License, version 2 (GPL-2.0)**.

See the [LICENSE](LICENSE) file for the full license text.

You may also read the GPL-2.0 at: <https://www.gnu.org/licenses/old-licenses/gpl-2.0.html>
