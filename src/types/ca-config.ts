export type KeyType = "rsa2048" | "rsa4096" | "ecp256" | "ecp384";
export type HashAlgorithm = "sha256" | "sha384" | "sha512" | "sha1";

export interface CaConfig {
  domain: string;
  outputDir: string;
  expertMode: boolean;
  keyType: KeyType;
  caDays: number;
  serverDays: number;
  caPassphrase?: string;
  serverPassphrase?: string;
  hash: HashAlgorithm;
  exportPkcs12: boolean;
  pkcs12Password?: string;
  caOrg?: string;
  caCn?: string;
  extraSans?: string;
}

export interface GenerateResult {
  outputDir: string;
  domain: string;
  caNotAfter: string;
  serverNotAfter: string;
  files: string[];
}

export interface OpenSslInfo {
  version: string;
  path: string;
}

export const DEFAULT_CONFIG: Omit<CaConfig, "domain" | "outputDir"> = {
  expertMode: false,
  keyType: "rsa2048",
  caDays: 3650,
  serverDays: 825,
  hash: "sha256",
  exportPkcs12: true,
};
