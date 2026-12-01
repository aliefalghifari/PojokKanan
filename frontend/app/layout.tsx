import type { Metadata } from "next";

import "./globals.css";

export const metadata: Metadata = {
  title: "Academic Hub",
  description: "Pusat pengelolaan aktivitas akademik personal",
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
