"use client";

import { useEffect, useState } from "react";
import { emailConfig, type EmailConfig, type SmtpConfigInput } from "@/lib/api";

// ============================================================
// Section SMTP
// ============================================================

function SmtpSection({
  current,
  onSaved,
}: {
  current?: EmailConfig["smtp"];
  onSaved: () => void;
}) {
  const [form, setForm] = useState<SmtpConfigInput>({
    host: current?.host ?? "smtp.gmail.com",
    port: current?.port ?? 587,
    username: current?.username ?? "",
    password: "",
    from_name: current?.from_name ?? "",
    from_email: current?.from_email ?? "",
  });
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);
  const [message, setMessage] = useState<{ type: "ok" | "error"; text: string } | null>(null);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    setMessage(null);
    try {
      await emailConfig.saveSMTP(form);
      setMessage({ type: "ok", text: "Configuration sauvegardée." });
      onSaved();
    } catch (err) {
      setMessage({ type: "error", text: String(err) });
    } finally {
      setSaving(false);
    }
  };

  const handleTest = async () => {
    setTesting(true);
    setMessage(null);
    try {
      const res = await emailConfig.testSMTP();
      setMessage({ type: "ok", text: res.message });
    } catch (err) {
      setMessage({ type: "error", text: String(err) });
    } finally {
      setTesting(false);
    }
  };

  return (
    <form onSubmit={handleSave} className="space-y-4">
      <div className="grid grid-cols-2 gap-4">
        <div>
          <label className="block text-xs font-medium text-gray-700 mb-1">Serveur SMTP</label>
          <input
            type="text"
            placeholder="smtp.gmail.com"
            value={form.host}
            onChange={(e) => setForm({ ...form, host: e.target.value })}
            className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
            required
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-gray-700 mb-1">Port</label>
          <input
            type="number"
            placeholder="587"
            value={form.port}
            onChange={(e) => setForm({ ...form, port: Number(e.target.value) })}
            className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
            required
          />
        </div>
      </div>

      <div>
        <label className="block text-xs font-medium text-gray-700 mb-1">Identifiant (email)</label>
        <input
          type="email"
          placeholder="votre@email.com"
          value={form.username}
          onChange={(e) => setForm({ ...form, username: e.target.value })}
          className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
          required
        />
      </div>

      <div>
        <label className="block text-xs font-medium text-gray-700 mb-1">
          Mot de passe{current ? " (laisser vide pour conserver)" : ""}
        </label>
        <input
          type="password"
          placeholder={current ? "••••••••" : "Mot de passe ou app password"}
          value={form.password}
          onChange={(e) => setForm({ ...form, password: e.target.value })}
          className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
          required={!current}
        />
        <p className="text-xs text-gray-400 mt-1">
          Pour Gmail : utilisez un{" "}
          <a
            href="https://myaccount.google.com/apppasswords"
            target="_blank"
            rel="noopener noreferrer"
            className="text-blue-500 hover:underline"
          >
            App Password
          </a>{" "}
          (compte avec 2FA activée).
        </p>
      </div>

      <div className="grid grid-cols-2 gap-4">
        <div>
          <label className="block text-xs font-medium text-gray-700 mb-1">Nom affiché</label>
          <input
            type="text"
            placeholder="Prénom Nom"
            value={form.from_name}
            onChange={(e) => setForm({ ...form, from_name: e.target.value })}
            className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
            required
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-gray-700 mb-1">Email expéditeur</label>
          <input
            type="email"
            placeholder="votre@email.com"
            value={form.from_email}
            onChange={(e) => setForm({ ...form, from_email: e.target.value })}
            className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
            required
          />
        </div>
      </div>

      {message && (
        <div
          className={`text-sm px-3 py-2 rounded-lg ${
            message.type === "ok"
              ? "bg-green-50 text-green-700 border border-green-200"
              : "bg-red-50 text-red-700 border border-red-200"
          }`}
        >
          {message.text}
        </div>
      )}

      <div className="flex gap-3">
        <button
          type="submit"
          disabled={saving}
          className="px-4 py-2 bg-blue-600 text-white text-sm font-medium rounded-lg hover:bg-blue-700 disabled:opacity-50"
        >
          {saving ? "Sauvegarde…" : "Sauvegarder"}
        </button>
        {current && (
          <button
            type="button"
            onClick={handleTest}
            disabled={testing}
            className="px-4 py-2 bg-gray-100 text-gray-700 text-sm font-medium rounded-lg hover:bg-gray-200 disabled:opacity-50"
          >
            {testing ? "Envoi…" : "Envoyer un test"}
          </button>
        )}
      </div>
    </form>
  );
}

// ============================================================
// Section Google
// ============================================================

function GoogleSection({
  current,
  onConnected,
}: {
  current?: EmailConfig["google"];
  onConnected: () => void;
}) {
  const [connecting, setConnecting] = useState(false);
  const [testing, setTesting] = useState(false);
  const [message, setMessage] = useState<{ type: "ok" | "error"; text: string } | null>(null);

  // Détecte le retour du callback Google
  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    if (params.get("google_connected") === "true") {
      setMessage({ type: "ok", text: "Compte Google connecté avec succès !" });
      onConnected();
      window.history.replaceState({}, "", "/settings");
    } else if (params.get("error")) {
      setMessage({ type: "error", text: `Erreur : ${params.get("error")}` });
      window.history.replaceState({}, "", "/settings");
    }
  }, [onConnected]);

  const handleConnect = async () => {
    setConnecting(true);
    setMessage(null);
    try {
      const { url } = await emailConfig.googleAuthUrl();
      window.location.href = url;
    } catch (err) {
      setMessage({ type: "error", text: String(err) });
      setConnecting(false);
    }
  };

  const handleTest = async () => {
    setTesting(true);
    setMessage(null);
    try {
      const res = await emailConfig.testGoogle();
      setMessage({ type: "ok", text: res.message });
    } catch (err) {
      setMessage({ type: "error", text: String(err) });
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="space-y-4">
      {current ? (
        <div className="flex items-center gap-3 bg-green-50 border border-green-200 rounded-lg px-4 py-3">
          <div className="w-8 h-8 rounded-full bg-green-100 flex items-center justify-center text-green-600 font-bold text-sm">
            G
          </div>
          <div>
            <p className="text-sm font-medium text-green-800">Compte connecté</p>
            <p className="text-xs text-green-600">{current.email}</p>
          </div>
          <div className="ml-auto flex gap-2">
            <button
              type="button"
              onClick={handleTest}
              disabled={testing}
              className="px-3 py-1.5 bg-white border border-green-300 text-green-700 text-xs font-medium rounded-lg hover:bg-green-50 disabled:opacity-50"
            >
              {testing ? "Envoi…" : "Tester"}
            </button>
            <button
              type="button"
              onClick={handleConnect}
              disabled={connecting}
              className="px-3 py-1.5 bg-white border border-gray-300 text-gray-600 text-xs font-medium rounded-lg hover:bg-gray-50 disabled:opacity-50"
            >
              Reconnecter
            </button>
          </div>
        </div>
      ) : (
        <div className="space-y-3">
          <p className="text-sm text-gray-500">
            Connectez votre compte Google pour envoyer vos candidatures directement depuis Gmail,
            sans configurer de mot de passe SMTP.
          </p>
          <button
            type="button"
            onClick={handleConnect}
            disabled={connecting}
            className="flex items-center gap-2 px-4 py-2.5 bg-white border border-gray-300 text-gray-700 text-sm font-medium rounded-lg hover:bg-gray-50 shadow-sm disabled:opacity-50"
          >
            <svg className="w-4 h-4" viewBox="0 0 24 24">
              <path
                fill="#4285F4"
                d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"
              />
              <path
                fill="#34A853"
                d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"
              />
              <path
                fill="#FBBC05"
                d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z"
              />
              <path
                fill="#EA4335"
                d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"
              />
            </svg>
            {connecting ? "Redirection…" : "Se connecter avec Google"}
          </button>
        </div>
      )}

      {message && (
        <div
          className={`text-sm px-3 py-2 rounded-lg ${
            message.type === "ok"
              ? "bg-green-50 text-green-700 border border-green-200"
              : "bg-red-50 text-red-700 border border-red-200"
          }`}
        >
          {message.text}
        </div>
      )}
    </div>
  );
}

// ============================================================
// Page principale
// ============================================================

export default function SettingsPage() {
  const [config, setConfig] = useState<EmailConfig | null>(null);
  const [activeProvider, setActiveProvider] = useState<"smtp" | "google">("smtp");
  const [deleting, setDeleting] = useState(false);

  const loadConfig = async () => {
    try {
      const c = await emailConfig.get();
      setConfig(c);
      if (c.provider) setActiveProvider(c.provider);
    } catch {
      setConfig({ configured: false });
    }
  };

  useEffect(() => {
    loadConfig();
  }, []);

  const handleDelete = async () => {
    if (!confirm("Supprimer la configuration email ? Vous ne pourrez plus envoyer de candidatures."))
      return;
    setDeleting(true);
    try {
      await emailConfig.delete();
      await loadConfig();
    } finally {
      setDeleting(false);
    }
  };

  return (
    <div className="p-6 max-w-2xl space-y-6">
      <h1 className="text-xl font-semibold text-gray-900">Paramètres</h1>

      {/* === Email d'envoi des candidatures === */}
      <div className="bg-white border border-gray-200 rounded-xl p-6">
        <div className="flex items-center justify-between mb-2">
          <h2 className="font-semibold text-gray-900">Email d'envoi des candidatures</h2>
          {config?.configured && (
            <span className="flex items-center gap-1.5 text-xs text-green-600 font-medium">
              <span className="w-2 h-2 bg-green-500 rounded-full" />
              Configuré ({config.provider === "smtp" ? "SMTP" : "Google"})
            </span>
          )}
        </div>
        <p className="text-sm text-gray-500 mb-5">
          Choisissez comment PostulApp enverra vos emails de candidature.
          L'email partira depuis votre propre adresse.
        </p>

        {/* Onglets SMTP / Google */}
        <div className="flex gap-1 bg-gray-100 p-1 rounded-lg mb-5 w-fit">
          <button
            type="button"
            onClick={() => setActiveProvider("smtp")}
            className={`px-4 py-1.5 text-sm font-medium rounded-md transition-colors ${
              activeProvider === "smtp"
                ? "bg-white text-gray-900 shadow-sm"
                : "text-gray-500 hover:text-gray-700"
            }`}
          >
            SMTP
          </button>
          <button
            type="button"
            onClick={() => setActiveProvider("google")}
            className={`px-4 py-1.5 text-sm font-medium rounded-md transition-colors ${
              activeProvider === "google"
                ? "bg-white text-gray-900 shadow-sm"
                : "text-gray-500 hover:text-gray-700"
            }`}
          >
            Google
          </button>
        </div>

        {activeProvider === "smtp" && (
          <SmtpSection
            current={config?.provider === "smtp" ? config.smtp ?? undefined : undefined}
            onSaved={loadConfig}
          />
        )}

        {activeProvider === "google" && (
          <GoogleSection
            current={config?.provider === "google" ? config.google ?? undefined : undefined}
            onConnected={loadConfig}
          />
        )}

        {config?.configured && (
          <div className="mt-5 pt-4 border-t border-gray-100">
            <button
              type="button"
              onClick={handleDelete}
              disabled={deleting}
              className="text-xs text-red-500 hover:text-red-700 disabled:opacity-50"
            >
              {deleting ? "Suppression…" : "Supprimer la configuration email"}
            </button>
          </div>
        )}
      </div>

      {/* === Discord OAuth === */}
      <div className="bg-white border border-gray-200 rounded-xl p-6">
        <h2 className="font-semibold text-gray-900 mb-4">Discord OAuth</h2>
        <p className="text-sm text-gray-500 mb-2">
          Pour activer la connexion Discord :
        </p>
        <ol className="text-sm text-gray-500 space-y-1 list-decimal list-inside">
          <li>
            Créez une application sur{" "}
            <a
              href="https://discord.com/developers/applications"
              target="_blank"
              rel="noopener noreferrer"
              className="text-blue-600 hover:underline"
            >
              discord.com/developers
            </a>
          </li>
          <li>Ajoutez l'URL de callback OAuth2</li>
          <li>
            Renseignez{" "}
            <code className="bg-gray-100 px-1 rounded text-xs">DISCORD_CLIENT_ID</code> et{" "}
            <code className="bg-gray-100 px-1 rounded text-xs">DISCORD_CLIENT_SECRET</code> dans le .env
          </li>
        </ol>
      </div>

      {/* === Claude AI === */}
      <div className="bg-white border border-gray-200 rounded-xl p-6">
        <h2 className="font-semibold text-gray-900 mb-4">Claude AI</h2>
        <p className="text-sm text-gray-500 mb-2">
          Pour activer la génération de lettres et emails par IA :
        </p>
        <ol className="text-sm text-gray-500 space-y-1 list-decimal list-inside">
          <li>
            Obtenez une clé API sur{" "}
            <a
              href="https://console.anthropic.com"
              target="_blank"
              rel="noopener noreferrer"
              className="text-blue-600 hover:underline"
            >
              console.anthropic.com
            </a>
          </li>
          <li>
            Renseignez{" "}
            <code className="bg-gray-100 px-1 rounded text-xs">ANTHROPIC_API_KEY</code> dans le .env
          </li>
        </ol>
      </div>

      {/* === Scraping === */}
      <div className="bg-white border border-gray-200 rounded-xl p-6">
        <h2 className="font-semibold text-gray-900 mb-4">Scraping</h2>
        <p className="text-sm text-gray-500">
          Le scraping se déclenche automatiquement toutes les{" "}
          <code className="bg-gray-100 px-1.5 py-0.5 rounded text-xs">SCRAPING_INTERVAL_HOURS</code>{" "}
          heures (défaut : 6h). Vous pouvez également le déclencher manuellement depuis le dashboard.
        </p>
      </div>
    </div>
  );
}
