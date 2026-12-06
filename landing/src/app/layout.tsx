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
  title: "dicta — Dictado local push-to-talk para macOS · por dotfn",
  description:
    "Dictado local en tu Mac con Whisper nativo en Metal y limpieza con modelos GGUF dentro de la app. Creado por Nicolás Jiménez (dotfn).",
  icons: {
    icon: "/favicon.png",
    apple: "/media/app-icon.png",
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
