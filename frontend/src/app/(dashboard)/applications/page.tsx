"use client";

import { useState, useEffect } from "react";
import Link from "next/link";
import { applications as appsApi, type Application } from "@/lib/api";
import { formatDate } from "@/lib/utils";

const STATUS_CONFIG: Record<string, { label: string; color: string }> = {
  pending: { label: "En attente", color: "bg-gray-100 text-gray-600" },
  sent: { label: "Envoyée", color: "bg-blue-100 text-blue-700" },
  confirmed: { label: "Confirmée", color: "bg-green-100 text-green-700" },
  failed: { label: "Échec", color: "bg-red-100 text-red-700" },
};

const RESPONSE_CONFIG: Record<string, { label: string; color: string }> = {
  interview: { label: "Entretien!", color: "bg-green-100 text-green-700" },
  rejection: { label: "Refus", color: "bg-red-100 text-red-700" },
  no_response: { label: "Sans réponse", color: "bg-gray-100 text-gray-500" },
};

export default function ApplicationsPage() {
  const [items, setItems] = useState<Application[]>([]);
  const [loading, setLoading] = useState(true);
  const [page, setPage] = useState(1);

  useEffect(() => {
    appsApi.list({ page }).then(res => {
      setItems(res.items);
    }).finally(() => setLoading(false));
  }, [page]);

  if (loading) {
    return (
      <div className="p-6">
        <div className="text-gray-400 text-sm">Chargement...</div>
      </div>
    );
  }

  return (
    <div className="p-6 max-w-4xl">
      <h1 className="text-xl font-semibold text-gray-900 mb-6">Mes candidatures</h1>

      {items.length === 0 ? (
        <div className="text-center py-16 text-gray-400">
          <p className="text-lg mb-2">Aucune candidature</p>
          <p className="text-sm">Acceptez des offres dans le dashboard pour démarrer.</p>
          <Link href="/jobs" className="mt-4 inline-block text-sm text-blue-600 hover:underline">
            Voir les offres →
          </Link>
        </div>
      ) : (
        <div className="space-y-3">
          {items.map(app => {
            const statusConf = STATUS_CONFIG[app.submission_status] ?? STATUS_CONFIG.pending;
            const responseConf = app.response_type ? RESPONSE_CONFIG[app.response_type] : null;

            return (
              <Link
                key={app.id}
                href={`/applications/${app.id}`}
                className="block bg-white border border-gray-200 rounded-lg p-4 hover:border-blue-300 hover:shadow-sm transition-all"
              >
                <div className="flex items-center justify-between">
                  <div>
                    <p className="font-medium text-gray-900">{app.job_title}</p>
                    <p className="text-sm text-gray-500 mt-0.5">{app.company}</p>
                  </div>
                  <div className="flex items-center gap-2">
                    {responseConf && (
                      <span className={`text-xs px-2 py-0.5 rounded-full font-medium ${responseConf.color}`}>
                        {responseConf.label}
                      </span>
                    )}
                    <span className={`text-xs px-2 py-0.5 rounded-full font-medium ${statusConf.color}`}>
                      {statusConf.label}
                    </span>
                  </div>
                </div>
                {app.submitted_at && (
                  <p className="text-xs text-gray-400 mt-2">
                    Envoyée le {formatDate(app.submitted_at)}
                  </p>
                )}
              </Link>
            );
          })}
        </div>
      )}
    </div>
  );
}
