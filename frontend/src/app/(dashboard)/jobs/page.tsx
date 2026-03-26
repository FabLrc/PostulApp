"use client";

import { useState, useEffect, useCallback, useRef } from "react";
import { useRouter } from "next/navigation";
import { jobs as jobsApi, scraping as scrapingApi, applications as appsApi, type UserJob, type JobDetail } from "@/lib/api";
import { formatRelativeDate, scoreToColor, scoreToBadge } from "@/lib/utils";

const JOB_STATUS_LABELS: Record<string, { label: string; color: string }> = {
  accepted: { label: "Acceptée", color: "bg-blue-100 text-blue-700" },
  generating: { label: "Génération IA...", color: "bg-purple-100 text-purple-700" },
  ready: { label: "Prête à envoyer", color: "bg-green-100 text-green-700" },
  submitting: { label: "Envoi en cours...", color: "bg-yellow-100 text-yellow-700" },
  applied: { label: "Candidature envoyée", color: "bg-teal-100 text-teal-700" },
  failed: { label: "Échec", color: "bg-red-100 text-red-700" },
};

const STATUS_TABS = [
  { key: "pending", label: "À examiner" },
  { key: "accepted", label: "Acceptées" },
  { key: "rejected", label: "Refusées" },
];

export default function JobsPage() {
  const router = useRouter();
  const [status, setStatus] = useState("pending");
  const [items, setItems] = useState<UserJob[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [loading, setLoading] = useState(true);
  const [selected, setSelected] = useState<JobDetail | null>(null);
  const [selectedItem, setSelectedItem] = useState<UserJob | null>(null);
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [stats, setStats] = useState<Record<string, number>>({});
  const [scraping, setScraping] = useState(false);
  const [generating, setGenerating] = useState(false);

  // Stable refs to avoid stale closures in keyboard handler
  const selectedRef = useRef(selected);
  const selectedIdxRef = useRef(selectedIdx);
  const itemsRef = useRef(items);
  const statusRef = useRef(status);
  selectedRef.current = selected;
  selectedIdxRef.current = selectedIdx;
  itemsRef.current = items;
  statusRef.current = status;

  const loadJobs = useCallback(async () => {
    setLoading(true);
    try {
      const res = await jobsApi.list({ status, page, limit: 20 });
      setItems(res.items);
      setTotal(res.total);
    } finally {
      setLoading(false);
    }
  }, [status, page]);

  useEffect(() => { loadJobs(); }, [loadJobs]);
  useEffect(() => { jobsApi.stats().then(setStats).catch(() => {}); }, []);

  const loadDetail = useCallback(async (job: UserJob) => {
    setSelectedItem(job);
    try {
      const detail = await jobsApi.get(job.id);
      setSelected(detail);
    } catch {}
  }, []);

  const handleGenerate = useCallback(async () => {
    const current = selectedRef.current;
    if (!current) return;
    setGenerating(true);
    try {
      const res = await appsApi.generate(current.id);
      router.push(`/applications/${res.application_id}`);
    } catch (e) {
      alert(e instanceof Error ? e.message : "Erreur lors de la génération");
    } finally {
      setGenerating(false);
    }
  }, [router]);

  const handleAccept = useCallback(async (id: string) => {
    await jobsApi.accept(id);
    setItems(prev => prev.filter(j => j.id !== id));
    setSelected(null);
    setSelectedItem(null);
    jobsApi.stats().then(setStats).catch(() => {});
  }, []);

  const handleReject = useCallback(async (id: string) => {
    await jobsApi.reject(id);
    setItems(prev => prev.filter(j => j.id !== id));
    setSelected(null);
    setSelectedItem(null);
    jobsApi.stats().then(setStats).catch(() => {});
  }, []);

  // Keyboard navigation — uses refs to avoid stale closures
  useEffect(() => {
    function handleKey(e: KeyboardEvent) {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
      if (statusRef.current !== "pending") return;

      const currentItems = itemsRef.current;
      const currentIdx = selectedIdxRef.current;
      const currentSelected = selectedRef.current;

      if (e.key === "j" || e.key === "ArrowDown") {
        const next = Math.min(currentIdx + 1, currentItems.length - 1);
        setSelectedIdx(next);
        if (currentItems[next]) loadDetail(currentItems[next]);
      } else if (e.key === "k" || e.key === "ArrowUp") {
        const prev = Math.max(currentIdx - 1, 0);
        setSelectedIdx(prev);
        if (currentItems[prev]) loadDetail(currentItems[prev]);
      } else if (e.key === "a" && currentSelected) {
        handleAccept(currentSelected.id);
      } else if (e.key === "r" && currentSelected) {
        handleReject(currentSelected.id);
      }
    }
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, [loadDetail, handleAccept, handleReject]);

  return (
    <div className="h-full flex flex-col">
      {/* Header */}
      <div className="bg-white border-b border-gray-200 px-6 py-4">
        <div className="flex items-center justify-between">
          <h1 className="text-xl font-semibold text-gray-900">Offres d'emploi</h1>
          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={async () => {
                setScraping(true);
                try { await scrapingApi.trigger(); await loadJobs(); jobsApi.stats().then(setStats).catch(() => {}); }
                finally { setScraping(false); }
              }}
              disabled={scraping}
              className="px-3 py-1.5 bg-indigo-600 hover:bg-indigo-700 disabled:bg-indigo-400 text-white text-sm rounded-lg transition-colors"
            >
              {scraping ? "Scraping..." : "Scraper WTTJ"}
            </button>
          <div className="flex items-center gap-2 text-sm text-gray-500">
            <kbd className="px-2 py-0.5 bg-gray-100 rounded text-xs">A</kbd> Accepter
            <kbd className="px-2 py-0.5 bg-gray-100 rounded text-xs">R</kbd> Refuser
            <kbd className="px-2 py-0.5 bg-gray-100 rounded text-xs">J/K</kbd> Naviguer
          </div>
          </div>
        </div>

        {/* Status tabs */}
        <div className="flex gap-1 mt-4">
          {STATUS_TABS.map(tab => (
            <button
              type="button"
              key={tab.key}
              onClick={() => { setStatus(tab.key); setPage(1); setSelected(null); }}
              className={`px-4 py-1.5 rounded-full text-sm font-medium transition-colors ${
                status === tab.key
                  ? "bg-blue-100 text-blue-700"
                  : "text-gray-500 hover:bg-gray-100"
              }`}
            >
              {tab.label}
              {stats[tab.key] !== undefined && (
                <span className="ml-1.5 text-xs text-gray-400">({stats[tab.key]})</span>
              )}
            </button>
          ))}
        </div>
      </div>

      {/* Two-panel layout */}
      <div className="flex-1 flex overflow-hidden">
        {/* Job list */}
        <div className="w-96 border-r border-gray-200 bg-white overflow-y-auto">
          {loading ? (
            <div className="p-6 text-center text-gray-400 text-sm">Chargement...</div>
          ) : items.length === 0 ? (
            <div className="p-6 text-center text-gray-400 text-sm">
              {status === "pending" ? "Aucune offre à examiner" : "Aucune offre"}
            </div>
          ) : (
            <div>
              {items.map((job, idx) => (
                <button
                  type="button"
                  key={job.id}
                  onClick={() => { loadDetail(job); setSelectedIdx(idx); }}
                  className={`w-full text-left p-4 border-b border-gray-100 hover:bg-gray-50 transition-colors ${
                    selected?.id === job.id ? "bg-blue-50 border-l-2 border-l-blue-500" : ""
                  }`}
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="flex-1 min-w-0">
                      <p className="font-medium text-gray-900 text-sm truncate">{job.title}</p>
                      <p className="text-gray-500 text-xs mt-0.5">{job.company}</p>
                    </div>
                    <span className={`text-xs font-medium ${scoreToColor(job.relevance_score)}`}>
                      {Math.round(job.relevance_score * 100)}%
                    </span>
                  </div>
                  <div className="flex items-center gap-2 mt-2 flex-wrap">
                    {job.location && (
                      <span className="text-xs text-gray-400">{job.location}</span>
                    )}
                    {job.is_remote && (
                      <span className="text-xs bg-green-100 text-green-700 px-1.5 py-0.5 rounded">Remote</span>
                    )}
                    {job.contract_type && (
                      <span className="text-xs bg-gray-100 text-gray-600 px-1.5 py-0.5 rounded">{job.contract_type}</span>
                    )}
                    <span className="text-xs text-gray-300 ml-auto">{job.source}</span>
                  </div>
                  <p className="text-xs text-gray-300 mt-1">{formatRelativeDate(job.created_at)}</p>
                </button>
              ))}

              {/* Pagination */}
              {total > 20 && (
                <div className="p-3 flex justify-between items-center">
                  <button
                    type="button"
                    onClick={() => setPage(p => Math.max(1, p - 1))}
                    disabled={page === 1}
                    className="text-xs text-blue-600 disabled:text-gray-300"
                  >
                    Précédent
                  </button>
                  <span className="text-xs text-gray-400">{page} / {Math.ceil(total / 20)}</span>
                  <button
                    type="button"
                    onClick={() => setPage(p => p + 1)}
                    disabled={page >= Math.ceil(total / 20)}
                    className="text-xs text-blue-600 disabled:text-gray-300"
                  >
                    Suivant
                  </button>
                </div>
              )}
            </div>
          )}
        </div>

        {/* Job detail */}
        <div className="flex-1 overflow-y-auto bg-white">
          {!selected ? (
            <div className="h-full flex items-center justify-center text-gray-400 text-sm">
              Sélectionnez une offre pour voir le détail
            </div>
          ) : (
            <div className="p-6 max-w-3xl">
              {/* Actions */}
              {status === "pending" && (
                <div className="flex gap-3 mb-6">
                  <button
                    type="button"
                    onClick={() => handleAccept(selected.id)}
                    className="flex-1 py-2.5 bg-green-600 hover:bg-green-700 text-white text-sm font-medium rounded-lg transition-colors"
                  >
                    Accepter (A)
                  </button>
                  <button
                    type="button"
                    onClick={() => handleReject(selected.id)}
                    className="flex-1 py-2.5 bg-red-50 hover:bg-red-100 text-red-600 text-sm font-medium rounded-lg border border-red-200 transition-colors"
                  >
                    Refuser (R)
                  </button>
                </div>
              )}

              {/* Post-acceptance actions */}
              {status === "accepted" && selectedItem && (() => {
                const jobStatus = selectedItem.status;
                const statusInfo = JOB_STATUS_LABELS[jobStatus];
                return (
                  <div className="mb-6">
                    {statusInfo && (
                      <div className={`inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium mb-4 ${statusInfo.color}`}>
                        {jobStatus === "generating" && <span className="animate-pulse">●</span>}
                        {jobStatus === "submitting" && <span className="animate-pulse">●</span>}
                        {statusInfo.label}
                      </div>
                    )}
                    <div className="flex gap-3">
                      {jobStatus === "accepted" && (
                        <button
                          type="button"
                          onClick={handleGenerate}
                          disabled={generating}
                          className="flex-1 py-2.5 bg-purple-600 hover:bg-purple-700 disabled:bg-purple-400 text-white text-sm font-medium rounded-lg transition-colors"
                        >
                          {generating ? "Génération en cours..." : "✨ Générer la candidature avec l'IA"}
                        </button>
                      )}
                      {(jobStatus === "ready" || jobStatus === "applied" || jobStatus === "failed") && selectedItem.application_id && (
                        <button
                          type="button"
                          onClick={() => router.push(`/applications/${selectedItem.application_id}`)}
                          className="flex-1 py-2.5 bg-blue-600 hover:bg-blue-700 text-white text-sm font-medium rounded-lg transition-colors"
                        >
                          Voir la candidature →
                        </button>
                      )}
                    </div>
                  </div>
                );
              })()}

              {/* Job header */}
              <div className="mb-6">
                <h2 className="text-2xl font-bold text-gray-900">{selected.job.title}</h2>
                <p className="text-lg text-gray-600 mt-1">{selected.job.company}</p>

                <div className="flex flex-wrap gap-2 mt-3">
                  {selected.job.location && (
                    <span className="text-sm text-gray-500">📍 {selected.job.location}</span>
                  )}
                  {selected.job.is_remote && (
                    <span className="text-sm bg-green-100 text-green-700 px-2 py-0.5 rounded-full">Remote</span>
                  )}
                  {selected.job.contract_type && (
                    <span className="text-sm bg-blue-100 text-blue-700 px-2 py-0.5 rounded-full">{selected.job.contract_type}</span>
                  )}
                  {selected.job.salary_text && (
                    <span className="text-sm bg-yellow-100 text-yellow-700 px-2 py-0.5 rounded-full">💰 {selected.job.salary_text}</span>
                  )}
                </div>

                {selected.relevance_score !== undefined && (
                  <div className="mt-3 flex items-center gap-2">
                    <div className="flex-1 bg-gray-100 rounded-full h-1.5">
                      <div
                        className="h-1.5 rounded-full bg-blue-500"
                        style={{ width: `${Math.round((selected.relevance_score ?? 0) * 100)}%` }}
                      />
                    </div>
                    <span className="text-xs text-gray-500">
                      {scoreToBadge(selected.relevance_score ?? 0)} ({Math.round((selected.relevance_score ?? 0) * 100)}%)
                    </span>
                  </div>
                )}

                {selected.job.technologies.length > 0 && (
                  <div className="flex flex-wrap gap-1.5 mt-3">
                    {selected.job.technologies.map(tech => (
                      <span key={tech} className="text-xs bg-gray-100 text-gray-600 px-2 py-0.5 rounded">
                        {tech}
                      </span>
                    ))}
                  </div>
                )}
              </div>

              {/* Description */}
              {selected.job.description_raw && (
                <div className="prose prose-sm max-w-none">
                  <h3 className="text-base font-semibold text-gray-900 mb-3">Description</h3>
                  <div className="text-sm text-gray-700 whitespace-pre-wrap leading-relaxed">
                    {selected.job.description_raw}
                  </div>
                </div>
              )}

              <div className="mt-6 pt-4 border-t border-gray-100 flex items-center gap-4">
                <a
                  href={selected.job.url}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-sm text-blue-600 hover:underline"
                >
                  Voir l'annonce originale →
                </a>
                <span className="text-xs text-gray-400">
                  Publiée {formatRelativeDate(selected.job.posted_at)}
                </span>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
