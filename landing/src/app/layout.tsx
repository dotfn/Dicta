import type { Metadata, Viewport } from "next";
import { Inter } from "next/font/google";
import "./globals.css";

const inter = Inter({
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
  variable: "--font-inter",
  display: "swap",
});

export const metadata: Metadata = {
  title: "Dicta — Local push-to-talk dictation for macOS · dotfn",
  description:
    "Local, private push-to-talk dictation for macOS Apple Silicon. Native Metal Whisper, optional in-app GGUF or BYOM cleanup, target-anchored pasting, and Apache-2.0 open source.",
  icons: {
    icon: "/favicon.png",
    apple: "/media/app-icon.png",
  },
  openGraph: {
    title: "Dicta — Local push-to-talk dictation for macOS",
    description:
      "Hold fn, speak in Spanish or English, and release. Native Metal Whisper, local GGUF or BYOM cleanup, and target-anchored pasting. Install via Homebrew.",
    type: "website",
  },
};

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="es" className={inter.variable}>
      <body>{children}</body>
    </html>
  );
}
