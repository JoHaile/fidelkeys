export const site = {
  name: "FidelKeys",
  version: "0.1.0",
  description:
    "Type Amharic (Ethiopic) on any Windows keyboard. A tiny native Rust tray app — two real Amharic layouts, no network, no telemetry.",
  url: process.env.NEXT_PUBLIC_SITE_URL ?? "http://localhost:3000",
  github: "https://github.com/JoHaile/fidelkeys",
  releases: "https://github.com/JoHaile/fidelkeys/releases",
  latestRelease: "https://github.com/JoHaile/fidelkeys/releases/latest",
  downloadExe: "https://github.com/JoHaile/fidelkeys/releases/latest/download/FidelKeys.exe",
  checksums: "https://github.com/JoHaile/fidelkeys/releases/latest/download/SHA256SUMS.txt",
  issues: "https://github.com/JoHaile/fidelkeys/issues",
  license: "https://github.com/JoHaile/fidelkeys/blob/main/LICENSE",
} as const;
