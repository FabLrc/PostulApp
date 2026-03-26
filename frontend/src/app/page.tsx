"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { getTokens } from "@/lib/auth";

export default function Home() {
  const router = useRouter();

  useEffect(() => {
    const tokens = getTokens();
    if (tokens) {
      router.replace("/jobs");
    } else {
      router.replace("/login");
    }
  }, [router]);

  return null;
}
