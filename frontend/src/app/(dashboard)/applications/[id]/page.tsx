"use client";

import { useState, useEffect, useRef } from "react";
import { useParams, useRouter } from "next/navigation";
import { applications as appsApi, type ApplicationDetail } from "@/lib/api";
import { formatDate } from "@/lib/utils";

export default function ApplicationDetailPage() {
  const { id } = useParams<{ id: string }>();
  const router = useRouter();
  const [app, setApp] = useState<ApplicationDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [saveStatus, setSaveStatus] = useState<"idle" | "saving" | "saved">("idle");
  const [editing, setEditing] = useState(false);
  const [coverLetter, setCoverLetter] = useState("");
  const [emailSubject, setEmailSubject] = useState("");
  const [emailBody, setEmailBody] = useState("");
  const [submissionTarget, setSubmissionTarget] = useState("");
  const pollingRef = useRef<ReturnType<typeof setInterval> | null>(null);

  function loadApp(data: ApplicationDetail) {
    setApp(data);
    // Only sync local state if not currently editing
    if (!editing) {
      setCoverLetter(data.generated_cover_letter ?? "");
      setEmailSubject(data.generated_email_subject ?? "");
      setEmailBody(data.generated_email_body ?? "");
      setSubmissionTarget(data.submission_target ?? "");
    }
  }

  useEffect(() => {
    appsApi.get(id).then(data => {
      loadApp(data);
    }).finally(() => setLoading(false));
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id]);

  // Poll while generating
  useEffect(() => {
    if (!app) return;
    const isGenerating = app.user_job_status === "generating";

    if (isGenerating) {
      pollingRef.current = setInterval(async () => {
        try {
          const fresh = await appsApi.get(id);
          loadApp(fresh);
          if (fresh.generated_cover_letter) {
            clearInterval(pollingRef.current!);
            pollingRef.current = null;
          }
        } catch {}
      }, 3000);
    }

    return () => {
      if (pollingRef.current) clearInterval(pollingRef.current);
    };
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [app?.user_job_status, id]);

  async function handleSave() {
    setSaveStatus("saving");
    try {
      await appsApi.update(id, {
        generated_cover_letter: coverLetter,
        generated_email_subject: emailSubject,
        generated_email_body: emailBody,
        submission_target: submissionTarget,
      });
      setEditing(false);
      setSaveStatus("saved");
      setTimeout(() => setSaveStatus("idle"), 2000);
    } catch {
      setSaveStatus("idle");
    }
  }

  async function handleSubmit() {
    if (!submissionTarget) {
      alert("Veuillez renseigner l'email du recruteur");
      return;
    }
    setSubmitting(true);
    try {
      await appsApi.submit(id);
      router.refresh();
    } finally {
      setSubmitting(false);
    }
  }

  if (loading) {
    return <div className="p-6 text-gray-400 text-sm">Chargement...</div>;
  }

  if (!app) {
    return <div className="p-6 text-red-500">Candidature introuvable</div>;
  }

  const isGenerating = app.user_job_status === "generating";
  const canSubmit = !isGenerating && app.submission_status === "pending" && (coverLetter || emailBody);

  return (
    <div className="p-6 max-w-3xl">
      <div className="flex items-center gap-4 mb-6">
        <button type="button" onClick={() => router.back()} className="text-gray-400 hover:text-gray-600">←</button>
        <div>
          <h1 className="text-xl font-semibold text-gray-900">{app.job_title}</h1>
          <p className="text-gray-500 text-sm">{app.company}</p>
        </div>
        <div className="ml-auto flex items-center gap-2">
          {saveStatus === "saved" && (
            <span className="text-xs text-green-600">✓ Enregistré</span>
          )}
          <span className={`text-xs px-2 py-1 rounded-full font-medium ${
            isGenerating ? "bg-purple-100 text-purple-700" :
            app.submission_status === "sent" ? "bg-green-100 text-green-700" :
            app.submission_status === "failed" ? "bg-red-100 text-red-700" :
            "bg-gray-100 text-gray-600"
          }`}>
            {isGenerating ? "⏳ Génération IA..." :
             app.submission_status === "sent" ? "Envoyée" :
             app.submission_status === "failed" ? "Échec" : "En attente"}
          </span>
        </div>
      </div>

      {/* Generating state */}
      {isGenerating && (
        <div className="bg-purple-50 border border-purple-200 rounded-lg p-4 mb-6 text-center">
          <p className="text-sm text-purple-700 font-medium">
            ✨ L'IA génère votre lettre de motivation et email...
          </p>
          <p className="text-xs text-purple-500 mt-1">Cela prend environ 15-30 secondes</p>
        </div>
      )}

      {/* Email recruteur */}
      <div className="bg-white border border-gray-200 rounded-lg p-4 mb-4">
        <label htmlFor="submission-target" className="block text-sm font-medium text-gray-700 mb-2">
          Email du recruteur / destinataire
        </label>
        <input
          id="submission-target"
          type="email"
          value={submissionTarget}
          onChange={e => setSubmissionTarget(e.target.value)}
          placeholder="recruteur@entreprise.fr"
          className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
        />
      </div>

      {/* Lettre de motivation */}
      <div className="bg-white border border-gray-200 rounded-lg p-4 mb-4">
        <div className="flex items-center justify-between mb-3">
          <h2 className="font-medium text-gray-900">Lettre de motivation</h2>
          <button
            type="button"
            onClick={() => setEditing(e => !e)}
            className="text-sm text-blue-600 hover:underline"
          >
            {editing ? "Annuler" : "Modifier"}
          </button>
        </div>
        {editing ? (
          <textarea
            value={coverLetter}
            onChange={e => setCoverLetter(e.target.value)}
            rows={12}
            title="Lettre de motivation"
            placeholder="Rédigez votre lettre de motivation..."
            className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 font-mono"
          />
        ) : (
          <div className="whitespace-pre-wrap text-sm text-gray-700 leading-relaxed">
            {coverLetter || <span className="text-gray-400 italic">Pas encore générée</span>}
          </div>
        )}
      </div>

      {/* Email */}
      <div className="bg-white border border-gray-200 rounded-lg p-4 mb-6">
        <h2 className="font-medium text-gray-900 mb-3">Email de candidature</h2>

        <div className="mb-3">
          <label className="block text-xs text-gray-500 mb-1">Sujet</label>
          {editing ? (
            <input
              type="text"
              value={emailSubject}
              onChange={e => setEmailSubject(e.target.value)}
              title="Sujet de l'email"
              placeholder="Candidature au poste de..."
              className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
            />
          ) : (
            <p className="text-sm text-gray-800 font-medium">
              {emailSubject || <span className="text-gray-400 italic">—</span>}
            </p>
          )}
        </div>

        <div>
          <label className="block text-xs text-gray-500 mb-1">Corps de l'email</label>
          {editing ? (
            <textarea
              value={emailBody}
              onChange={e => setEmailBody(e.target.value)}
              rows={6}
              title="Corps de l'email"
              placeholder="Madame, Monsieur,..."
              className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
            />
          ) : (
            <div className="whitespace-pre-wrap text-sm text-gray-700 leading-relaxed">
              {emailBody || <span className="text-gray-400 italic">Pas encore généré</span>}
            </div>
          )}
        </div>
      </div>

      {/* Actions */}
      <div className="flex gap-3">
        {editing && (
          <button
            type="button"
            onClick={handleSave}
            disabled={saveStatus === "saving"}
            className="flex-1 py-2.5 bg-gray-900 hover:bg-gray-800 disabled:bg-gray-500 text-white text-sm font-medium rounded-lg transition-colors"
          >
            {saveStatus === "saving" ? "Enregistrement..." : "Enregistrer les modifications"}
          </button>
        )}
        {canSubmit && !editing && (
          <button
            type="button"
            onClick={handleSubmit}
            disabled={submitting}
            className="flex-1 py-2.5 bg-blue-600 hover:bg-blue-700 disabled:bg-blue-400 text-white text-sm font-medium rounded-lg transition-colors"
          >
            {submitting ? "Envoi en cours..." : "Envoyer la candidature"}
          </button>
        )}
        {app.submission_status === "sent" && app.submitted_at && (
          <p className="text-sm text-green-600 text-center py-2.5">
            Candidature envoyée le {formatDate(app.submitted_at)}
          </p>
        )}
      </div>

      {/* Lien offre */}
      <div className="mt-4 pt-4 border-t border-gray-100">
        <a href={app.job_url} target="_blank" rel="noopener noreferrer"
           className="text-sm text-blue-600 hover:underline">
          Voir l'annonce originale →
        </a>
      </div>
    </div>
  );
}
