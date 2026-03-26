"use client";

import { auth as authApi, type User } from "./api";

export function getTokens() {
  if (typeof window === "undefined") return null;
  const access = localStorage.getItem("access_token");
  const refresh = localStorage.getItem("refresh_token");
  return access && refresh ? { access, refresh } : null;
}

export function saveTokens(accessToken: string, refreshToken: string) {
  localStorage.setItem("access_token", accessToken);
  localStorage.setItem("refresh_token", refreshToken);
}

export function clearTokens() {
  localStorage.removeItem("access_token");
  localStorage.removeItem("refresh_token");
}

export async function refreshAccessToken(): Promise<boolean> {
  const tokens = getTokens();
  if (!tokens) return false;

  try {
    const result = await authApi.refresh(tokens.refresh);
    saveTokens(result.access_token, result.refresh_token);
    return true;
  } catch {
    clearTokens();
    return false;
  }
}

export async function getCurrentUser(): Promise<User | null> {
  try {
    return await authApi.me();
  } catch {
    return null;
  }
}
