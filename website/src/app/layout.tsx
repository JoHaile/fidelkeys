import type { Metadata, Viewport } from "next";
import "./globals.css";
import { site } from "@/lib/site";

export const metadata: Metadata = {
  metadataBase: new URL(site.url),
  title: {
    default: "FidelKeys — Type Amharic on any Windows keyboard",
    template: "%s · FidelKeys",
  },
  description: site.description,
  applicationName: "FidelKeys",
  keywords: [
    "Amharic keyboard",
    "Ethiopic",
    "Windows",
    "FidelKeys",
    "Phonetic SERA",
    "Power Ge'ez",
    "Rust",
    "transliteration",
  ],
  alternates: { canonical: "/" },
  openGraph: {
    type: "website",
    url: "/",
    siteName: "FidelKeys",
    title: "FidelKeys — Type Amharic on any Windows keyboard",
    description: site.description,
    images: [{ url: "/shots/panel-general.png", alt: "FidelKeys control panel — General page" }],
  },
  twitter: {
    card: "summary_large_image",
    title: "FidelKeys — Type Amharic on any Windows keyboard",
    description: site.description,
    images: ["/shots/panel-general.png"],
  },
  icons: {
    icon: [{ url: "/favicon.png", type: "image/png" }],
    apple: [{ url: "/icons/fidelkeys.png" }],
  },
  robots: { index: true, follow: true },
};

export const viewport: Viewport = {
  themeColor: "#040a07",
  width: "device-width",
  initialScale: 1,
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
