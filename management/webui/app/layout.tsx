import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Alice 管理コンソール",
  description: "RPi ルーター/DNS 管理 UI (Phase 1)",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="ja">
      <body className="min-h-screen bg-zinc-950 text-zinc-100 antialiased">
        {children}
      </body>
    </html>
  );
}
