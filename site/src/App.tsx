import { Navbar } from "./components/Navbar";
import { Hero } from "./components/Hero";
import { UsageSection } from "./components/UsageSection";
import { PipelineSection } from "./components/PipelineSection";
import { CapabilitiesSection } from "./components/CapabilitiesSection";
import { HowItWorksSection } from "./components/HowItWorksSection";
import { FinalCta } from "./components/FinalCta";
import { Footer } from "./components/Footer";
import { useScrollReveal } from "./hooks/useScrollReveal";
import { useReducedMotion } from "./hooks/useReducedMotion";

export default function App() {
  const reduced = useReducedMotion();
  useScrollReveal(!reduced);

  return (
    <div className="min-h-screen flex flex-col bg-cinema-bg">
      <Navbar />
      <main id="top" className="flex-1 flex flex-col">
        <Hero />
        <UsageSection />
        <PipelineSection />
        <CapabilitiesSection />
        <HowItWorksSection />
        <FinalCta />
      </main>
      <Footer />
    </div>
  );
}
