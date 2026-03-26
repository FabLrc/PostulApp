"use client";

import { useState, useEffect, useRef } from "react";
import {
  profile as profileApi,
  skills as skillsApi,
  experiences as experiencesApi,
  educations as educationsApi,
  languages as languagesApi,
  certifications as certificationsApi,
  projects as projectsApi,
  type Profile,
  type Skill,
  type Experience,
  type Education,
  type Language,
  type Certification,
  type Project,
} from "@/lib/api";

const TABS = [
  { key: "profile", label: "Profil" },
  { key: "skills", label: "Compétences" },
  { key: "experiences", label: "Expériences" },
  { key: "education", label: "Formation" },
  { key: "languages", label: "Langues" },
  { key: "projects", label: "Projets" },
] as const;

type Tab = (typeof TABS)[number]["key"];

export default function ProfilePage() {
  const [tab, setTab] = useState<Tab>("profile");

  return (
    <div className="p-6 max-w-4xl">
      <h1 className="text-xl font-semibold text-gray-900 mb-4">Mon profil</h1>

      {/* Tab nav */}
      <div className="flex gap-1 border-b border-gray-200 mb-6">
        {TABS.map((t) => (
          <button
            key={t.key}
            onClick={() => setTab(t.key)}
            className={`px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
              tab === t.key
                ? "border-blue-600 text-blue-600"
                : "border-transparent text-gray-500 hover:text-gray-700"
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>

      {tab === "profile" && <ProfileTab />}
      {tab === "skills" && <SkillsTab />}
      {tab === "experiences" && <ExperiencesTab />}
      {tab === "education" && <EducationTab />}
      {tab === "languages" && <LanguagesTab />}
      {tab === "projects" && <ProjectsTab />}
    </div>
  );
}

// ============================================================
// Tab: Profil principal
// ============================================================

type SaveStatus = "idle" | "pending" | "saving" | "saved" | "error";

function ProfileTab() {
  const [data, setData] = useState<Partial<Profile>>({});
  const [loading, setLoading] = useState(true);
  const [saveStatus, setSaveStatus] = useState<SaveStatus>("idle");
  const [saveError, setSaveError] = useState<string | null>(null);
  const [cvFile, setCvFile] = useState<File | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const dataRef = useRef<Partial<Profile>>({});
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    profileApi.get().then((p) => { setData(p); dataRef.current = p; }).catch(() => {}).finally(() => setLoading(false));
  }, []);

  async function doSave(current: Partial<Profile>) {
    setSaveStatus("saving");
    setSaveError(null);
    try {
      await profileApi.update(current);
      // Fetch uniquement la complétude — ne pas écraser tout le state
      const refreshed = await profileApi.get();
      // Mettre à jour seulement profile_completeness et cv_last_updated sans toucher aux champs texte
      setData((prev) => ({
        ...prev,
        profile_completeness: refreshed.profile_completeness,
        cv_last_updated: refreshed.cv_last_updated,
      }));
      setSaveStatus("saved");
      setTimeout(() => setSaveStatus("idle"), 2500);
    } catch (e) {
      setSaveError(e instanceof Error ? e.message : "Erreur lors de la sauvegarde");
      setSaveStatus("error");
    }
  }

  function set(field: keyof Profile, value: unknown) {
    const next = { ...dataRef.current, [field]: value };
    dataRef.current = next;
    setData(next);
    scheduleSave(next);
  }

  function setArray(field: keyof Profile, rawValue: string) {
    const arr = rawValue.split(",").map((s) => s.trim()).filter(Boolean);
    const next = { ...dataRef.current, [field]: arr };
    dataRef.current = next;
    setData(next);
    scheduleSave(next);
  }

  function scheduleSave(current: Partial<Profile>) {
    if (timerRef.current) clearTimeout(timerRef.current);
    setSaveStatus("pending");
    timerRef.current = setTimeout(() => doSave(current), 1500);
  }

  async function handleCvUpload() {
    if (!cvFile) return;
    setSaveStatus("saving");
    try {
      await profileApi.uploadCv(cvFile);
      setCvFile(null);
      const refreshed = await profileApi.get();
      setData(refreshed);
      dataRef.current = refreshed;
      setSaveStatus("saved");
      setTimeout(() => setSaveStatus("idle"), 2500);
    } catch (e) {
      setSaveError(e instanceof Error ? e.message : "Erreur upload CV");
      setSaveStatus("error");
    }
  }

  if (loading) return <div className="text-gray-400 text-sm">Chargement...</div>;

  const completeness = data.profile_completeness ?? 0;

  const statusLabel = {
    idle: null,
    pending: <span className="text-xs text-gray-400">En attente de sauvegarde...</span>,
    saving: <span className="text-xs text-blue-500">Enregistrement...</span>,
    saved: <span className="text-xs text-green-600 font-medium">✓ Enregistré</span>,
    error: <span className="text-xs text-red-500">{saveError}</span>,
  }[saveStatus];

  return (
    <div>
      <div className="flex items-center justify-between mb-6">
        <div className="flex items-center gap-3">
          <div className="w-28 h-2 bg-gray-100 rounded-full">
            <div className="h-2 bg-blue-500 rounded-full transition-all duration-500" style={{ width: `${completeness}%` }} />
          </div>
          <span className="text-sm text-gray-500">{completeness}% complet</span>
          {statusLabel}
        </div>
        <button
          type="button"
          onClick={() => { if (timerRef.current) clearTimeout(timerRef.current); doSave(dataRef.current); }}
          disabled={saveStatus === "saving"}
          className="px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:bg-blue-400 text-white text-sm font-medium rounded-lg transition-colors"
        >
          {saveStatus === "saving" ? "Enregistrement..." : "Enregistrer"}
        </button>
      </div>

      <div className="space-y-4">
        <Section title="Informations personnelles">
          <div className="grid grid-cols-2 gap-4">
            <Field label="Prénom" value={data.first_name ?? ""} onChange={(v) => set("first_name", v)} />
            <Field label="Nom" value={data.last_name ?? ""} onChange={(v) => set("last_name", v)} />
            <Field label="Email de contact" value={data.email_contact ?? ""} onChange={(v) => set("email_contact", v)} type="email" />
            <Field label="Téléphone" value={data.phone ?? ""} onChange={(v) => set("phone", v)} />
            <Field label="Ville" value={data.address_city ?? ""} onChange={(v) => set("address_city", v)} />
            <Field label="Pays" value={data.address_country ?? "FR"} onChange={(v) => set("address_country", v)} />
            <Field label="LinkedIn" value={data.linkedin_url ?? ""} onChange={(v) => set("linkedin_url", v)} placeholder="https://linkedin.com/in/..." />
            <Field label="Portfolio" value={data.portfolio_url ?? ""} onChange={(v) => set("portfolio_url", v)} />
            <Field label="GitHub" value={data.github_url ?? ""} onChange={(v) => set("github_url", v)} />
            <Field label="Nationalité" value={data.nationality ?? ""} onChange={(v) => set("nationality", v)} />
          </div>
        </Section>

        <Section title="Résumé professionnel">
          <Field label="Titre / Headline" value={data.headline ?? ""} onChange={(v) => set("headline", v)} placeholder="ex: Développeur Rust | 5 ans | Backend" />
          <TextArea label="Résumé professionnel" value={data.professional_summary ?? ""} onChange={(v) => set("professional_summary", v)} rows={5} placeholder="Décrivez votre parcours, vos forces, votre vision..." />
          <TextArea label="Objectif de carrière" value={data.career_objective ?? ""} onChange={(v) => set("career_objective", v)} rows={3} placeholder="Ce que vous recherchez dans votre prochain poste..." />
          <TextArea label="Ce qui vous différencie" value={data.unique_value ?? ""} onChange={(v) => set("unique_value", v)} rows={3} />
          <TextArea label="Ce que vous ne souhaitez PAS faire" value={data.what_i_dont_want ?? ""} onChange={(v) => set("what_i_dont_want", v)} rows={2} />
          <TextArea label="Préférences culture d'entreprise" value={data.culture_preferences ?? ""} onChange={(v) => set("culture_preferences", v)} rows={2} />
        </Section>

        <Section title="Préférences de recherche">
          <TagField label="Postes recherchés" value={(data.target_job_titles ?? []).join(", ")} onChange={(v) => setArray("target_job_titles", v)} placeholder="Développeur Backend, Software Engineer, ..." />
          <TagField label="Mots-clés de recherche" value={(data.job_keywords ?? []).join(", ")} onChange={(v) => setArray("job_keywords", v)} placeholder="rust, backend, api, ..." />
          <TagField label="Mots-clés à exclure" value={(data.excluded_keywords ?? []).join(", ")} onChange={(v) => setArray("excluded_keywords", v)} placeholder="junior, stage, php, ..." />
          <TagField label="Localisations" value={(data.preferred_locations ?? []).join(", ")} onChange={(v) => setArray("preferred_locations", v)} placeholder="Paris, Lyon, Remote, ..." />
          <TagField label="Entreprises cibles" value={(data.target_companies ?? []).join(", ")} onChange={(v) => setArray("target_companies", v)} />
          <TagField label="Entreprises blacklistées" value={(data.blacklisted_companies ?? []).join(", ")} onChange={(v) => setArray("blacklisted_companies", v)} />
          <div className="grid grid-cols-2 gap-4 mt-2">
            <SelectField label="Télétravail" value={data.remote_preference ?? "indifferent"} onChange={(v) => set("remote_preference", v)}
              options={[{ value: "full_remote", label: "Télétravail total" }, { value: "hybrid", label: "Hybride" }, { value: "on_site", label: "Sur site" }, { value: "indifferent", label: "Indifférent" }]} />
            <Field label="Types de contrat" value={(data.preferred_contract_types ?? []).join(", ")} onChange={(v) => setArray("preferred_contract_types", v)} placeholder="CDI, CDD, Freelance, ..." />
            <NumberField label="Salaire min (€/an)" value={data.salary_min} onChange={(v) => set("salary_min", v)} placeholder="45000" />
            <NumberField label="Salaire max (€/an)" value={data.salary_max} onChange={(v) => set("salary_max", v)} placeholder="65000" />
            <NumberField label="TJM min (€/j)" value={data.daily_rate_min} onChange={(v) => set("daily_rate_min", v)} placeholder="500" />
            <NumberField label="TJM max (€/j)" value={data.daily_rate_max} onChange={(v) => set("daily_rate_max", v)} placeholder="700" />
            <NumberField label="Préavis (jours)" value={data.notice_period_days} onChange={(v) => set("notice_period_days", v)} placeholder="30" />
          </div>
        </Section>

        <Section title="Paramètres de candidature">
          <div className="grid grid-cols-2 gap-4">
            <SelectField label="Langue des candidatures" value={data.application_language ?? "fr"} onChange={(v) => set("application_language", v)}
              options={[{ value: "fr", label: "Français" }, { value: "en", label: "English" }, { value: "both", label: "Auto" }]} />
            <SelectField label="Ton des lettres" value={data.cover_letter_tone ?? "balanced"} onChange={(v) => set("cover_letter_tone", v)}
              options={[{ value: "formal", label: "Formel" }, { value: "balanced", label: "Équilibré" }, { value: "casual", label: "Décontracté" }]} />
            <Field label="Email pour les réponses" value={data.preferred_reply_email ?? ""} onChange={(v) => set("preferred_reply_email", v)} type="email" />
          </div>
        </Section>

        <Section title="CV & Lettre de base">
          <div className="mb-4">
            <label className="block text-sm font-medium text-gray-700 mb-2">
              CV (PDF)
              {data.cv_last_updated && (
                <span className="ml-2 text-xs text-gray-400">
                  Mis à jour le {new Date(data.cv_last_updated).toLocaleDateString("fr-FR")}
                </span>
              )}
            </label>
            <button type="button" onClick={() => fileRef.current?.click()} className="w-full border-2 border-dashed border-gray-300 rounded-lg p-6 text-center cursor-pointer hover:border-blue-400 hover:bg-blue-50 transition-colors">
              {cvFile ? (
                <p className="text-sm text-blue-600">{cvFile.name}</p>
              ) : (
                <>
                  <p className="text-sm text-gray-500">Cliquez pour uploader votre CV</p>
                  <p className="text-xs text-gray-400 mt-1">PDF uniquement, max 10 MB</p>
                </>
              )}
            </button>
            <input ref={fileRef} type="file" accept=".pdf" className="hidden" title="Sélectionner un fichier CV (PDF)" aria-label="Sélectionner un fichier CV" onChange={(e) => setCvFile(e.target.files?.[0] ?? null)} />
          </div>
          {cvFile && (
            <button type="button" onClick={handleCvUpload} className="mt-2 px-4 py-1.5 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
              Uploader "{cvFile.name}"
            </button>
          )}
          <TextArea label="Lettre de motivation de base (optionnel)" value={data.base_cover_letter ?? ""} onChange={(v) => set("base_cover_letter", v)} rows={8} placeholder="Votre lettre générique que l'IA utilisera comme base..." />
        </Section>
      </div>
    </div>
  );
}

// ============================================================
// Tab: Compétences
// ============================================================

const SKILL_LEVELS = ["beginner", "intermediate", "advanced", "expert"];
const SKILL_CATEGORIES = ["language", "framework", "tool", "database", "cloud", "methodology", "domain", "soft_skill"];
const LEVEL_LABELS: Record<string, string> = { beginner: "Débutant", intermediate: "Intermédiaire", advanced: "Avancé", expert: "Expert" };
const CAT_LABELS: Record<string, string> = { language: "Langage", framework: "Framework", tool: "Outil", database: "Base de données", cloud: "Cloud", methodology: "Méthode", domain: "Domaine", soft_skill: "Soft skill" };

const emptySkill = (): Omit<Skill, "id"> => ({ name: "", category: "language", level: "intermediate", is_primary: false });

function SkillsTab() {
  const [items, setItems] = useState<Skill[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState<Omit<Skill, "id"> | null>(null);
  const [editId, setEditId] = useState<string | null>(null);

  useEffect(() => { skillsApi.list().then(setItems).catch(() => {}).finally(() => setLoading(false)); }, []);

  async function handleSave() {
    if (!form) return;
    if (editId) {
      await skillsApi.update(editId, form);
      setItems((prev) => prev.map((s) => (s.id === editId ? { ...s, ...form } : s)));
    } else {
      const { id } = await skillsApi.create(form);
      setItems((prev) => [...prev, { id, ...form }]);
    }
    setForm(null);
    setEditId(null);
  }

  async function handleDelete(id: string) {
    await skillsApi.delete(id);
    setItems((prev) => prev.filter((s) => s.id !== id));
  }

  function startEdit(skill: Skill) {
    setEditId(skill.id);
    setForm({ name: skill.name, category: skill.category, level: skill.level, years_experience: skill.years_experience, is_primary: skill.is_primary });
  }

  if (loading) return <div className="text-gray-400 text-sm">Chargement...</div>;

  return (
    <div>
      <div className="flex justify-between items-center mb-4">
        <p className="text-sm text-gray-500">{items.length} compétence{items.length !== 1 ? "s" : ""}</p>
        <button type="button" onClick={() => { setForm(emptySkill()); setEditId(null); }} className="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
          + Ajouter
        </button>
      </div>

      {form && (
        <div className="bg-blue-50 border border-blue-200 rounded-xl p-4 mb-4 grid grid-cols-2 gap-3">
          <Field label="Compétence" value={form.name} onChange={(v) => setForm({ ...form, name: v })} />
          <SelectField label="Catégorie" value={form.category ?? "language"} onChange={(v) => setForm({ ...form, category: v })}
            options={SKILL_CATEGORIES.map((c) => ({ value: c, label: CAT_LABELS[c] ?? c }))} />
          <SelectField label="Niveau" value={form.level ?? "intermediate"} onChange={(v) => setForm({ ...form, level: v })}
            options={SKILL_LEVELS.map((l) => ({ value: l, label: LEVEL_LABELS[l] ?? l }))} />
          <NumberField label="Années d'expérience" value={form.years_experience} onChange={(v) => setForm({ ...form, years_experience: v ?? undefined })} />
          <label className="flex items-center gap-2 text-sm text-gray-700 col-span-2">
            <input type="checkbox" checked={form.is_primary} onChange={(e) => setForm({ ...form, is_primary: e.target.checked })} />
            Compétence principale (mise en avant)
          </label>
          <div className="col-span-2 flex gap-2">
            <button type="button" onClick={handleSave} className="px-4 py-1.5 bg-blue-600 text-white text-sm rounded-lg">
              {editId ? "Mettre à jour" : "Ajouter"}
            </button>
            <button type="button" onClick={() => { setForm(null); setEditId(null); }} className="px-4 py-1.5 text-gray-500 text-sm border rounded-lg">
              Annuler
            </button>
          </div>
        </div>
      )}

      <div className="flex flex-wrap gap-2">
        {items.map((skill) => (
          <div key={skill.id} className={`flex items-center gap-2 px-3 py-1.5 rounded-full border text-sm ${skill.is_primary ? "bg-blue-50 border-blue-200 text-blue-800" : "bg-gray-50 border-gray-200 text-gray-700"}`}>
            {skill.is_primary && <span className="text-yellow-500">★</span>}
            <span className="font-medium">{skill.name}</span>
            {skill.level && <span className="text-xs opacity-60">{LEVEL_LABELS[skill.level] ?? skill.level}</span>}
            <button type="button" onClick={() => startEdit(skill)} className="text-gray-400 hover:text-blue-600 text-xs">✏</button>
            <button type="button" onClick={() => handleDelete(skill.id)} className="text-gray-400 hover:text-red-500 text-xs">✕</button>
          </div>
        ))}
        {items.length === 0 && !form && (
          <p className="text-sm text-gray-400">Aucune compétence ajoutée. Cliquez sur "+ Ajouter" pour commencer.</p>
        )}
      </div>
    </div>
  );
}

// ============================================================
// Tab: Expériences
// ============================================================

const EMPLOYMENT_TYPES = ["CDI", "CDD", "Freelance", "Stage", "Alternance", "Bénévolat"];
const emptyExp = (): Omit<Experience, "id"> => ({
  company_name: "", job_title: "", employment_type: "CDI", location: "", is_remote: false,
  start_date: "", end_date: "", description: "", achievements: [], technologies: [], managed_people: 0,
});

function ExperiencesTab() {
  const [items, setItems] = useState<Experience[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState<Omit<Experience, "id"> | null>(null);
  const [editId, setEditId] = useState<string | null>(null);
  const [achievementsText, setAchievementsText] = useState("");
  const [techText, setTechText] = useState("");

  useEffect(() => { experiencesApi.list().then(setItems).catch(() => {}).finally(() => setLoading(false)); }, []);

  async function handleSave() {
    if (!form) return;
    const data = {
      ...form,
      achievements: achievementsText.split("\n").map((s) => s.trim()).filter(Boolean),
      technologies: techText.split(",").map((s) => s.trim()).filter(Boolean),
    };
    if (editId) {
      await experiencesApi.update(editId, data);
      setItems((prev) => prev.map((e) => (e.id === editId ? { id: editId, ...data } : e)));
    } else {
      const { id } = await experiencesApi.create(data);
      setItems((prev) => [{ id, ...data }, ...prev]);
    }
    setForm(null);
    setEditId(null);
  }

  async function handleDelete(id: string) {
    await experiencesApi.delete(id);
    setItems((prev) => prev.filter((e) => e.id !== id));
  }

  function startEdit(exp: Experience) {
    setEditId(exp.id);
    setForm({ ...exp });
    setAchievementsText(exp.achievements.join("\n"));
    setTechText(exp.technologies.join(", "));
  }

  function startAdd() {
    setForm(emptyExp());
    setEditId(null);
    setAchievementsText("");
    setTechText("");
  }

  if (loading) return <div className="text-gray-400 text-sm">Chargement...</div>;

  return (
    <div>
      <div className="flex justify-between items-center mb-4">
        <p className="text-sm text-gray-500">{items.length} expérience{items.length !== 1 ? "s" : ""}</p>
        <button type="button" onClick={startAdd} className="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
          + Ajouter
        </button>
      </div>

      {form && (
        <div className="bg-blue-50 border border-blue-200 rounded-xl p-4 mb-4 space-y-3">
          <div className="grid grid-cols-2 gap-3">
            <Field label="Entreprise" value={form.company_name} onChange={(v) => setForm({ ...form, company_name: v })} />
            <Field label="Poste" value={form.job_title} onChange={(v) => setForm({ ...form, job_title: v })} />
            <SelectField label="Type de contrat" value={form.employment_type ?? "CDI"} onChange={(v) => setForm({ ...form, employment_type: v })}
              options={EMPLOYMENT_TYPES.map((t) => ({ value: t, label: t }))} />
            <Field label="Lieu" value={form.location ?? ""} onChange={(v) => setForm({ ...form, location: v })} />
            <Field label="Début (YYYY-MM)" value={form.start_date ?? ""} onChange={(v) => setForm({ ...form, start_date: v })} placeholder="2020-03" />
            <Field label="Fin (YYYY-MM, vide = actuel)" value={form.end_date ?? ""} onChange={(v) => setForm({ ...form, end_date: v })} placeholder="2023-06" />
          </div>
          <label className="flex items-center gap-2 text-sm text-gray-700">
            <input type="checkbox" checked={form.is_remote} onChange={(e) => setForm({ ...form, is_remote: e.target.checked })} />
            Télétravail
          </label>
          <TextArea label="Description du rôle" value={form.description ?? ""} onChange={(v) => setForm({ ...form, description: v })} rows={3} />
          <TextArea label="Réalisations (une par ligne)" value={achievementsText} onChange={setAchievementsText} rows={3} placeholder="Réduit le temps de chargement de 40%&#10;Managé une équipe de 4 développeurs" />
          <Field label="Technologies (séparées par virgule)" value={techText} onChange={setTechText} placeholder="Rust, PostgreSQL, Docker, ..." />
          <div className="flex gap-2">
            <button type="button" onClick={handleSave} className="px-4 py-1.5 bg-blue-600 text-white text-sm rounded-lg">
              {editId ? "Mettre à jour" : "Ajouter"}
            </button>
            <button type="button" onClick={() => { setForm(null); setEditId(null); }} className="px-4 py-1.5 text-gray-500 text-sm border rounded-lg">
              Annuler
            </button>
          </div>
        </div>
      )}

      <div className="space-y-3">
        {items.map((exp) => (
          <div key={exp.id} className="bg-white border border-gray-200 rounded-xl p-4">
            <div className="flex justify-between items-start">
              <div>
                <p className="font-semibold text-gray-900">{exp.job_title}</p>
                <p className="text-sm text-gray-600">{exp.company_name} · {exp.employment_type}</p>
                <p className="text-xs text-gray-400 mt-0.5">
                  {exp.start_date} → {exp.end_date || "Aujourd'hui"}
                  {exp.location && ` · ${exp.location}`}
                  {exp.is_remote && " · Remote"}
                </p>
              </div>
              <div className="flex gap-2">
                <button type="button" onClick={() => startEdit(exp)} className="text-xs text-blue-600 hover:underline">Modifier</button>
                <button type="button" onClick={() => handleDelete(exp.id)} className="text-xs text-red-500 hover:underline">Supprimer</button>
              </div>
            </div>
            {exp.description && <p className="text-sm text-gray-600 mt-2">{exp.description}</p>}
            {exp.technologies.length > 0 && (
              <div className="flex flex-wrap gap-1 mt-2">
                {exp.technologies.map((t) => (
                  <span key={t} className="text-xs bg-gray-100 text-gray-600 px-1.5 py-0.5 rounded">{t}</span>
                ))}
              </div>
            )}
          </div>
        ))}
        {items.length === 0 && !form && <p className="text-sm text-gray-400">Aucune expérience ajoutée.</p>}
      </div>
    </div>
  );
}

// ============================================================
// Tab: Formation
// ============================================================

const DEGREE_TYPES = ["Bac", "BTS", "BUT", "Licence", "Master", "Ingénieur", "MBA", "Doctorat", "Autre"];
const MENTIONS = ["", "Assez Bien", "Bien", "Très Bien", "Félicitations"];
const emptyEdu = (): Omit<Education, "id"> => ({ institution_name: "", degree_type: "Master", degree_title: "" });

function EducationTab() {
  const [items, setItems] = useState<Education[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState<Omit<Education, "id"> | null>(null);
  const [editId, setEditId] = useState<string | null>(null);

  useEffect(() => { educationsApi.list().then(setItems).catch(() => {}).finally(() => setLoading(false)); }, []);

  async function handleSave() {
    if (!form) return;
    if (editId) {
      await educationsApi.update(editId, form);
      setItems((prev) => prev.map((e) => (e.id === editId ? { id: editId, ...form } : e)));
    } else {
      const { id } = await educationsApi.create(form);
      setItems((prev) => [{ id, ...form }, ...prev]);
    }
    setForm(null);
    setEditId(null);
  }

  async function handleDelete(id: string) {
    await educationsApi.delete(id);
    setItems((prev) => prev.filter((e) => e.id !== id));
  }

  if (loading) return <div className="text-gray-400 text-sm">Chargement...</div>;

  return (
    <div>
      <div className="flex justify-between items-center mb-4">
        <p className="text-sm text-gray-500">{items.length} formation{items.length !== 1 ? "s" : ""}</p>
        <button type="button" onClick={() => { setForm(emptyEdu()); setEditId(null); }} className="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
          + Ajouter
        </button>
      </div>

      {form && (
        <div className="bg-blue-50 border border-blue-200 rounded-xl p-4 mb-4 grid grid-cols-2 gap-3">
          <Field label="Établissement" value={form.institution_name} onChange={(v) => setForm({ ...form, institution_name: v })} />
          <SelectField label="Type de diplôme" value={form.degree_type ?? "Master"} onChange={(v) => setForm({ ...form, degree_type: v })}
            options={DEGREE_TYPES.map((t) => ({ value: t, label: t }))} />
          <Field label="Intitulé du diplôme" value={form.degree_title ?? ""} onChange={(v) => setForm({ ...form, degree_title: v })} placeholder="Informatique et Réseaux" />
          <Field label="Spécialisation" value={form.specialization ?? ""} onChange={(v) => setForm({ ...form, specialization: v })} />
          <Field label="Début (YYYY-MM)" value={form.start_date ?? ""} onChange={(v) => setForm({ ...form, start_date: v })} />
          <Field label="Fin (YYYY-MM)" value={form.end_date ?? ""} onChange={(v) => setForm({ ...form, end_date: v })} />
          <SelectField label="Mention" value={form.mention ?? ""} onChange={(v) => setForm({ ...form, mention: v })}
            options={MENTIONS.map((m) => ({ value: m, label: m || "Sans mention" }))} />
          <div className="col-span-2 flex gap-2">
            <button type="button" onClick={handleSave} className="px-4 py-1.5 bg-blue-600 text-white text-sm rounded-lg">
              {editId ? "Mettre à jour" : "Ajouter"}
            </button>
            <button type="button" onClick={() => { setForm(null); setEditId(null); }} className="px-4 py-1.5 text-gray-500 text-sm border rounded-lg">
              Annuler
            </button>
          </div>
        </div>
      )}

      <div className="space-y-3">
        {items.map((edu) => (
          <div key={edu.id} className="bg-white border border-gray-200 rounded-xl p-4 flex justify-between items-start">
            <div>
              <p className="font-semibold text-gray-900">{edu.degree_type} {edu.degree_title}</p>
              <p className="text-sm text-gray-600">{edu.institution_name}</p>
              <p className="text-xs text-gray-400 mt-0.5">
                {edu.start_date} → {edu.end_date}
                {edu.mention && ` · ${edu.mention}`}
              </p>
            </div>
            <div className="flex gap-2">
              <button type="button" onClick={() => { setEditId(edu.id); setForm({ ...edu }); }} className="text-xs text-blue-600 hover:underline">Modifier</button>
              <button type="button" onClick={() => handleDelete(edu.id)} className="text-xs text-red-500 hover:underline">Supprimer</button>
            </div>
          </div>
        ))}
        {items.length === 0 && !form && <p className="text-sm text-gray-400">Aucune formation ajoutée.</p>}
      </div>
    </div>
  );
}

// ============================================================
// Tab: Langues
// ============================================================

const LANG_LEVELS = ["native", "C2", "C1", "B2", "B1", "A2", "A1"];
const emptyLang = (): Omit<Language, "id"> => ({ language_name: "", level: "B2" });

function LanguagesTab() {
  const [items, setItems] = useState<Language[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState<Omit<Language, "id"> | null>(null);
  const [editId, setEditId] = useState<string | null>(null);
  const [certs, setCerts] = useState<Certification[]>([]);
  const [certForm, setCertForm] = useState<Omit<Certification, "id"> | null>(null);
  const [certEditId, setCertEditId] = useState<string | null>(null);

  useEffect(() => {
    languagesApi.list().then(setItems).catch(() => {}).finally(() => setLoading(false));
    certificationsApi.list().then(setCerts).catch(() => {});
  }, []);

  async function saveLang() {
    if (!form) return;
    if (editId) {
      await languagesApi.update(editId, form);
      setItems((prev) => prev.map((l) => (l.id === editId ? { id: editId, ...form } : l)));
    } else {
      const { id } = await languagesApi.create(form);
      setItems((prev) => [...prev, { id, ...form }]);
    }
    setForm(null);
    setEditId(null);
  }

  async function saveCert() {
    if (!certForm) return;
    if (certEditId) {
      await certificationsApi.update(certEditId, certForm);
      setCerts((prev) => prev.map((c) => (c.id === certEditId ? { id: certEditId, ...certForm } : c)));
    } else {
      const { id } = await certificationsApi.create(certForm);
      setCerts((prev) => [...prev, { id, ...certForm }]);
    }
    setCertForm(null);
    setCertEditId(null);
  }

  if (loading) return <div className="text-gray-400 text-sm">Chargement...</div>;

  return (
    <div className="space-y-6">
      {/* Langues */}
      <div>
        <div className="flex justify-between items-center mb-3">
          <h3 className="font-medium text-gray-900">Langues</h3>
          <button type="button" onClick={() => { setForm(emptyLang()); setEditId(null); }} className="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
            + Ajouter
          </button>
        </div>

        {form && (
          <div className="bg-blue-50 border border-blue-200 rounded-xl p-4 mb-3 grid grid-cols-2 gap-3">
            <Field label="Langue" value={form.language_name} onChange={(v) => setForm({ ...form, language_name: v })} placeholder="Français, English, ..." />
            <SelectField label="Niveau" value={form.level ?? "B2"} onChange={(v) => setForm({ ...form, level: v })}
              options={LANG_LEVELS.map((l) => ({ value: l, label: l === "native" ? "Langue maternelle" : l }))} />
            <Field label="Certification (ex: TOEIC)" value={form.certification_name ?? ""} onChange={(v) => setForm({ ...form, certification_name: v })} />
            <Field label="Score" value={form.certification_score ?? ""} onChange={(v) => setForm({ ...form, certification_score: v })} placeholder="930/990" />
            <div className="col-span-2 flex gap-2">
              <button type="button" onClick={saveLang} className="px-4 py-1.5 bg-blue-600 text-white text-sm rounded-lg">{editId ? "Mettre à jour" : "Ajouter"}</button>
              <button type="button" onClick={() => { setForm(null); setEditId(null); }} className="px-4 py-1.5 text-gray-500 text-sm border rounded-lg">Annuler</button>
            </div>
          </div>
        )}

        <div className="space-y-2">
          {items.map((lang) => (
            <div key={lang.id} className="bg-white border border-gray-200 rounded-lg p-3 flex items-center justify-between">
              <div>
                <span className="font-medium text-gray-900">{lang.language_name}</span>
                <span className="ml-2 text-sm text-gray-500">{lang.level === "native" ? "Langue maternelle" : lang.level}</span>
                {lang.certification_name && <span className="ml-2 text-xs text-gray-400">{lang.certification_name} {lang.certification_score}</span>}
              </div>
              <div className="flex gap-2">
                <button type="button" onClick={() => { setEditId(lang.id); setForm({ ...lang }); }} className="text-xs text-blue-600 hover:underline">Modifier</button>
                <button type="button" onClick={async () => { await languagesApi.delete(lang.id); setItems((p) => p.filter((l) => l.id !== lang.id)); }} className="text-xs text-red-500 hover:underline">Supprimer</button>
              </div>
            </div>
          ))}
          {items.length === 0 && !form && <p className="text-sm text-gray-400">Aucune langue ajoutée.</p>}
        </div>
      </div>

      {/* Certifications */}
      <div>
        <div className="flex justify-between items-center mb-3">
          <h3 className="font-medium text-gray-900">Certifications</h3>
          <button type="button" onClick={() => { setCertForm({ name: "" }); setCertEditId(null); }} className="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
            + Ajouter
          </button>
        </div>

        {certForm && (
          <div className="bg-blue-50 border border-blue-200 rounded-xl p-4 mb-3 grid grid-cols-2 gap-3">
            <Field label="Nom" value={certForm.name} onChange={(v) => setCertForm({ ...certForm, name: v })} placeholder="AWS Certified Developer" />
            <Field label="Organisme" value={certForm.issuing_org ?? ""} onChange={(v) => setCertForm({ ...certForm, issuing_org: v })} placeholder="Amazon Web Services" />
            <Field label="Date obtention (YYYY-MM)" value={certForm.obtained_date ?? ""} onChange={(v) => setCertForm({ ...certForm, obtained_date: v })} />
            <Field label="Date expiration (YYYY-MM)" value={certForm.expiry_date ?? ""} onChange={(v) => setCertForm({ ...certForm, expiry_date: v })} />
            <Field label="URL credential" value={certForm.credential_url ?? ""} onChange={(v) => setCertForm({ ...certForm, credential_url: v })} />
            <div className="col-span-2 flex gap-2">
              <button type="button" onClick={saveCert} className="px-4 py-1.5 bg-blue-600 text-white text-sm rounded-lg">{certEditId ? "Mettre à jour" : "Ajouter"}</button>
              <button type="button" onClick={() => { setCertForm(null); setCertEditId(null); }} className="px-4 py-1.5 text-gray-500 text-sm border rounded-lg">Annuler</button>
            </div>
          </div>
        )}

        <div className="space-y-2">
          {certs.map((cert) => (
            <div key={cert.id} className="bg-white border border-gray-200 rounded-lg p-3 flex items-center justify-between">
              <div>
                <span className="font-medium text-gray-900">{cert.name}</span>
                {cert.issuing_org && <span className="ml-2 text-sm text-gray-500">{cert.issuing_org}</span>}
                {cert.obtained_date && <span className="ml-2 text-xs text-gray-400">{cert.obtained_date}</span>}
              </div>
              <div className="flex gap-2">
                <button type="button" onClick={() => { setCertEditId(cert.id); setCertForm({ ...cert }); }} className="text-xs text-blue-600 hover:underline">Modifier</button>
                <button type="button" onClick={async () => { await certificationsApi.delete(cert.id); setCerts((p) => p.filter((c) => c.id !== cert.id)); }} className="text-xs text-red-500 hover:underline">Supprimer</button>
              </div>
            </div>
          ))}
          {certs.length === 0 && !certForm && <p className="text-sm text-gray-400">Aucune certification ajoutée.</p>}
        </div>
      </div>
    </div>
  );
}

// ============================================================
// Tab: Projets
// ============================================================

const emptyProject = (): Omit<Project, "id"> => ({
  name: "", description: "", role: "", technologies: [], url_github: "", url_live: "", impact: "", is_featured: false,
});

function ProjectsTab() {
  const [items, setItems] = useState<Project[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState<Omit<Project, "id"> | null>(null);
  const [editId, setEditId] = useState<string | null>(null);
  const [techText, setTechText] = useState("");

  useEffect(() => { projectsApi.list().then(setItems).catch(() => {}).finally(() => setLoading(false)); }, []);

  async function handleSave() {
    if (!form) return;
    const data = { ...form, technologies: techText.split(",").map((s) => s.trim()).filter(Boolean) };
    if (editId) {
      await projectsApi.update(editId, data);
      setItems((prev) => prev.map((p) => (p.id === editId ? { id: editId, ...data } : p)));
    } else {
      const { id } = await projectsApi.create(data);
      setItems((prev) => [{ id, ...data }, ...prev]);
    }
    setForm(null);
    setEditId(null);
  }

  function startEdit(proj: Project) {
    setEditId(proj.id);
    setForm({ ...proj });
    setTechText(proj.technologies.join(", "));
  }

  if (loading) return <div className="text-gray-400 text-sm">Chargement...</div>;

  return (
    <div>
      <div className="flex justify-between items-center mb-4">
        <p className="text-sm text-gray-500">{items.length} projet{items.length !== 1 ? "s" : ""}</p>
        <button type="button" onClick={() => { setForm(emptyProject()); setEditId(null); setTechText(""); }} className="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700">
          + Ajouter
        </button>
      </div>

      {form && (
        <div className="bg-blue-50 border border-blue-200 rounded-xl p-4 mb-4 space-y-3">
          <div className="grid grid-cols-2 gap-3">
            <Field label="Nom du projet" value={form.name} onChange={(v) => setForm({ ...form, name: v })} />
            <Field label="Rôle" value={form.role ?? ""} onChange={(v) => setForm({ ...form, role: v })} placeholder="Créateur et mainteneur" />
            <Field label="GitHub" value={form.url_github ?? ""} onChange={(v) => setForm({ ...form, url_github: v })} placeholder="https://github.com/..." />
            <Field label="URL live" value={form.url_live ?? ""} onChange={(v) => setForm({ ...form, url_live: v })} />
          </div>
          <TextArea label="Description" value={form.description ?? ""} onChange={(v) => setForm({ ...form, description: v })} rows={3} />
          <Field label="Technologies (séparées par virgule)" value={techText} onChange={setTechText} placeholder="Rust, Next.js, PostgreSQL, ..." />
          <TextArea label="Impact / Résultats" value={form.impact ?? ""} onChange={(v) => setForm({ ...form, impact: v })} rows={2} placeholder="500 étoiles GitHub, 1000 utilisateurs actifs, ..." />
          <label className="flex items-center gap-2 text-sm text-gray-700">
            <input type="checkbox" checked={form.is_featured} onChange={(e) => setForm({ ...form, is_featured: e.target.checked })} />
            Projet mis en avant (inclus dans les candidatures)
          </label>
          <div className="flex gap-2">
            <button type="button" onClick={handleSave} className="px-4 py-1.5 bg-blue-600 text-white text-sm rounded-lg">{editId ? "Mettre à jour" : "Ajouter"}</button>
            <button type="button" onClick={() => { setForm(null); setEditId(null); }} className="px-4 py-1.5 text-gray-500 text-sm border rounded-lg">Annuler</button>
          </div>
        </div>
      )}

      <div className="space-y-3">
        {items.map((proj) => (
          <div key={proj.id} className="bg-white border border-gray-200 rounded-xl p-4">
            <div className="flex justify-between items-start">
              <div className="flex items-center gap-2">
                {proj.is_featured && <span className="text-xs bg-yellow-100 text-yellow-700 px-2 py-0.5 rounded-full">⭐ Mis en avant</span>}
                <p className="font-semibold text-gray-900">{proj.name}</p>
                {proj.role && <span className="text-sm text-gray-500">· {proj.role}</span>}
              </div>
              <div className="flex gap-2">
                <button type="button" onClick={() => startEdit(proj)} className="text-xs text-blue-600 hover:underline">Modifier</button>
                <button type="button" onClick={async () => { await projectsApi.delete(proj.id); setItems((p) => p.filter((i) => i.id !== proj.id)); }} className="text-xs text-red-500 hover:underline">Supprimer</button>
              </div>
            </div>
            {proj.description && <p className="text-sm text-gray-600 mt-2">{proj.description}</p>}
            <div className="flex items-center gap-3 mt-2">
              {proj.technologies.map((t) => (
                <span key={t} className="text-xs bg-gray-100 text-gray-600 px-1.5 py-0.5 rounded">{t}</span>
              ))}
              {proj.url_github && <a href={proj.url_github} target="_blank" rel="noopener noreferrer" className="text-xs text-blue-600 hover:underline">GitHub →</a>}
              {proj.url_live && <a href={proj.url_live} target="_blank" rel="noopener noreferrer" className="text-xs text-blue-600 hover:underline">Live →</a>}
            </div>
          </div>
        ))}
        {items.length === 0 && !form && <p className="text-sm text-gray-400">Aucun projet ajouté.</p>}
      </div>
    </div>
  );
}

// ============================================================
// Composants helper réutilisables
// ============================================================

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  const [open, setOpen] = useState(true);
  return (
    <div className="bg-white border border-gray-200 rounded-xl">
      <button type="button" onClick={() => setOpen((o) => !o)} className="w-full flex items-center justify-between p-4 text-left">
        <h2 className="font-semibold text-gray-900">{title}</h2>
        <span className="text-gray-400 text-sm">{open ? "▲" : "▼"}</span>
      </button>
      {open && <div className="px-4 pb-4 space-y-4">{children}</div>}
    </div>
  );
}

function Field({ label, value, onChange, type = "text", placeholder }: {
  label: string; value: string; onChange: (v: string) => void; type?: string; placeholder?: string;
}) {
  return (
    <div>
      <label className="block text-sm font-medium text-gray-700 mb-1">{label}</label>
      <input type={type} value={value} onChange={(e) => onChange(e.target.value)} placeholder={placeholder}
        className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500" />
    </div>
  );
}

function NumberField({ label, value, onChange, placeholder }: {
  label: string; value?: number; onChange: (v: number | null) => void; placeholder?: string;
}) {
  return (
    <div>
      <label className="block text-sm font-medium text-gray-700 mb-1">{label}</label>
      <input type="number" value={value ?? ""} onChange={(e) => onChange(e.target.value ? parseInt(e.target.value) : null)} placeholder={placeholder}
        className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500" />
    </div>
  );
}

function TextArea({ label, value, onChange, rows = 3, placeholder }: {
  label: string; value: string; onChange: (v: string) => void; rows?: number; placeholder?: string;
}) {
  return (
    <div>
      <label className="block text-sm font-medium text-gray-700 mb-1">{label}</label>
      <textarea value={value} onChange={(e) => onChange(e.target.value)} rows={rows} placeholder={placeholder}
        className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 resize-y" />
    </div>
  );
}

function SelectField({ label, value, onChange, options }: {
  label: string; value: string; onChange: (v: string) => void; options: { value: string; label: string }[];
}) {
  return (
    <div>
      <label className="block text-sm font-medium text-gray-700 mb-1">{label}</label>
      <select value={value} onChange={(e) => onChange(e.target.value)} title={label}
        className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500">
        {options.map((o) => <option key={o.value} value={o.value}>{o.label}</option>)}
      </select>
    </div>
  );
}

function TagField({ label, value, onChange, placeholder }: {
  label: string; value: string; onChange: (v: string) => void; placeholder?: string;
}) {
  const [local, setLocal] = useState(value);
  const isFocused = useRef(false);

  // Ne synchronise depuis le parent QUE si le champ n'est pas focalisé
  // (évite d'écraser la saisie en cours lors d'un autosave)
  useEffect(() => {
    if (!isFocused.current) {
      setLocal(value);
    }
  }, [value]);

  return (
    <div>
      <label className="block text-sm font-medium text-gray-700 mb-1">
        {label}
        <span className="text-gray-400 font-normal ml-1 text-xs">(séparés par des virgules)</span>
      </label>
      <input
        type="text"
        value={local}
        onChange={(e) => setLocal(e.target.value)}
        onFocus={() => { isFocused.current = true; }}
        onBlur={() => { isFocused.current = false; onChange(local); }}
        placeholder={placeholder}
        className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
      />
    </div>
  );
}
