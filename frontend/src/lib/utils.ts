import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatDate(date: string | undefined): string {
  if (!date) return "—";
  return new Date(date).toLocaleDateString("fr-FR", {
    day: "2-digit",
    month: "short",
    year: "numeric",
  });
}

export function formatRelativeDate(date: string | undefined): string {
  if (!date) return "—";
  const now = new Date();
  const d = new Date(date);
  const diff = now.getTime() - d.getTime();
  const days = Math.floor(diff / (1000 * 60 * 60 * 24));

  if (days === 0) return "Aujourd'hui";
  if (days === 1) return "Hier";
  if (days < 7) return `Il y a ${days} jours`;
  if (days < 30) return `Il y a ${Math.floor(days / 7)} semaines`;
  return formatDate(date);
}

export function scoreToColor(score: number): string {
  if (score >= 0.75) return "text-green-600";
  if (score >= 0.5) return "text-yellow-600";
  return "text-gray-400";
}

export function scoreToBadge(score: number): string {
  if (score >= 0.75) return "Très pertinent";
  if (score >= 0.5) return "Pertinent";
  return "Peu pertinent";
}
