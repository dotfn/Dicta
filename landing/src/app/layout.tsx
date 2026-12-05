import type { Metadata, Viewport } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "dicta — Dictado local push-to-talk para macOS",
  description:
    "Dictado local en tu Mac con Whisper nativo en Metal y limpieza con modelos GGUF dentro de la app. Español e inglés desde el día 1, sin cuentas ni nube.",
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
    <html lang="es">
      <body>{children}</body>
    </html>
  );
}
