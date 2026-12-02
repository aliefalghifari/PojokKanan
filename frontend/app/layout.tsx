import type { Metadata, Viewport } from "next";

import "./globals.css";

export const metadata: Metadata = {
  title: {
    default: "Academic Hub",
    template: "%s · Academic Hub",
  },
  description:
    "Ruang kerja akademik personal untuk mata kuliah, jadwal, tugas, dan RPS.",
};

export const viewport: Viewport = {
  themeColor: [
    { media: "(prefers-color-scheme: light)", color: "#f6f5f1" },
    { media: "(prefers-color-scheme: dark)", color: "#12120f" },
  ],
};

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="id">
      <body className="min-h-dvh bg-canvas text-ink">{children}</body>
    </html>
  );
}
