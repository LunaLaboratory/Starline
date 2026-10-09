"use client"

import { useSyncExternalStore } from "react";

function subscribe(callback: () => void) {
  window.addEventListener("hashchange", callback);
  return () => window.removeEventListener("hashchange", callback);
}

function snapshot() {
  const h = window.location.hash;
  if (!h || h === "#") return "/";
  return h.startsWith("#") ? h.slice(1) : `/${h}`;
}

/** Current hash path (e.g. `/wireless/ap`). Defaults to `/`. */
export function useHash() {
  return useSyncExternalStore(subscribe, snapshot, () => "/");
}

/** Normalize a sidebar url (`#/...`) to a hash path for comparison. */
export function hashOf(url: string) {
  if (!url || url === "#") return "/";
  return url.startsWith("#") ? url.slice(1) || "/" : url;
}
