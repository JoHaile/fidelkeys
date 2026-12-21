import { site } from "@/lib/site";
import { Nav } from "@/components/landing/Nav";
import { Hero } from "@/components/landing/Hero";
import { Stats } from "@/components/landing/Stats";
import { Features } from "@/components/landing/Features";
import { Modes } from "@/components/landing/Modes";
import { Screenshots } from "@/components/landing/Screenshots";
import { Download } from "@/components/landing/Download";
import { Privacy } from "@/components/landing/Privacy";
import { ContactSection } from "@/components/landing/ContactSection";
import { Footer } from "@/components/landing/Footer";

const jsonLd = {
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: "FidelKeys",
  operatingSystem: "Windows 10, Windows 11",
  applicationCategory: "UtilitiesApplication",
  softwareVersion: site.version,
  license: "https://opensource.org/licenses/MIT",
  description: site.description,
  downloadUrl: site.downloadExe,
  codeRepository: site.github,
  offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
};

export default function HomePage() {
  return (
    <>
      <script
        type="application/ld+json"
        // Static, developer-authored JSON — safe to inline.
        dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
      />
      <Nav />
      <main>
        <Hero />
        <Stats />
        <Features />
        <Modes />
        <Screenshots />
        <Download />
        <Privacy />
        <ContactSection />
      </main>
      <Footer />
    </>
  );
}
