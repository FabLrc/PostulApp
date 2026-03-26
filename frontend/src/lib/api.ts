const API_BASE = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost/api";

type RequestOptions = {
  method?: string;
  body?: unknown;
  token?: string;
};

async function request<T>(path: string, opts: RequestOptions = {}): Promise<T> {
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
  };

  const token = opts.token ?? (typeof window !== "undefined"
    ? localStorage.getItem("access_token")
    : null);

  if (token) {
    headers["Authorization"] = `Bearer ${token}`;
  }

  const res = await fetch(`${API_BASE}${path}`, {
    method: opts.method ?? "GET",
    headers,
    body: opts.body ? JSON.stringify(opts.body) : undefined,
  });

  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: res.statusText }));
    throw new Error(err.error ?? "Request failed");
  }

  return res.json() as Promise<T>;
}

// ============================================================
// Auth
// ============================================================

export interface AuthResponse {
  user_id: string;
  access_token: string;
  refresh_token: string;
  expires_in: number;
}

export interface User {
  id: string;
  email: string;
  discord_id?: string;
  display_name: string;
  avatar_url?: string;
  is_admin: boolean;
}

export const auth = {
  register: (email: string, password: string, displayName: string) =>
    request<AuthResponse>("/auth/register", {
      method: "POST",
      body: { email, password, display_name: displayName },
    }),

  login: (email: string, password: string) =>
    request<AuthResponse>("/auth/login", {
      method: "POST",
      body: { email, password },
    }),

  refresh: (refreshToken: string) =>
    request<AuthResponse>("/auth/refresh", {
      method: "POST",
      body: { refresh_token: refreshToken },
    }),

  me: () => request<User>("/auth/me"),

  discordLoginUrl: () => `${API_BASE}/auth/discord`,
};

// ============================================================
// Profile
// ============================================================

export interface Profile {
  id: string;
  user_id: string;
  first_name?: string;
  last_name?: string;
  email_contact?: string;
  phone?: string;
  address_city?: string;
  address_country: string;
  linkedin_url?: string;
  portfolio_url?: string;
  github_url?: string;
  nationality?: string;
  drivers_license: string[];
  headline?: string;
  professional_summary?: string;
  career_objective?: string;
  unique_value?: string;
  what_i_dont_want?: string;
  culture_preferences?: string;
  target_job_titles: string[];
  target_sectors: string[];
  job_keywords: string[];
  excluded_keywords: string[];
  blacklisted_companies: string[];
  target_companies: string[];
  preferred_locations: string[];
  remote_preference?: string;
  relocation_ok: boolean;
  preferred_contract_types: string[];
  salary_min?: number;
  salary_max?: number;
  salary_currency: string;
  daily_rate_min?: number;
  daily_rate_max?: number;
  notice_period_days?: number;
  application_language: string;
  cover_letter_tone: string;
  preferred_reply_email?: string;
  base_cover_letter?: string;
  profile_completeness: number;
  cv_last_updated?: string;
}

export const profile = {
  get: () => request<Profile>("/profile"),
  update: (data: Partial<Profile>) =>
    request<{ updated: boolean }>("/profile", { method: "PATCH", body: data }),
  uploadCv: async (file: File): Promise<{ message: string; path: string }> => {
    const token = localStorage.getItem("access_token");
    const formData = new FormData();
    formData.append("cv", file);

    const res = await fetch(`${API_BASE}/profile/cv`, {
      method: "POST",
      headers: token ? { Authorization: `Bearer ${token}` } : {},
      body: formData,
    });

    if (!res.ok) {
      const err = await res.json().catch(() => ({ error: res.statusText }));
      throw new Error(err.error ?? "Upload failed");
    }
    return res.json();
  },
};

// ============================================================
// Jobs
// ============================================================

export interface UserJob {
  id: string;
  job_id: string;
  title: string;
  company: string;
  location?: string;
  contract_type?: string;
  salary_text?: string;
  is_remote: boolean;
  technologies: string[];
  relevance_score: number;
  status: string;
  source: string;
  created_at: string;
  application_id?: string;
}

export interface JobDetail {
  id: string;
  status: string;
  relevance_score?: number;
  user_notes?: string;
  reviewed_at?: string;
  job: {
    id: string;
    title: string;
    company: string;
    location?: string;
    is_remote: boolean;
    contract_type?: string;
    salary_text?: string;
    salary_min?: number;
    salary_max?: number;
    description_raw?: string;
    technologies: string[];
    posted_at?: string;
    url: string;
    source: string;
  };
}

export interface JobsResponse {
  items: UserJob[];
  total: number;
  page: number;
  limit: number;
  pages: number;
}

export const jobs = {
  list: (params?: { status?: string; page?: number; limit?: number }) => {
    const qs = new URLSearchParams();
    if (params?.status) qs.set("status", params.status);
    if (params?.page) qs.set("page", String(params.page));
    if (params?.limit) qs.set("limit", String(params.limit));
    return request<JobsResponse>(`/jobs?${qs}`);
  },

  get: (id: string) => request<JobDetail>(`/jobs/${id}`),

  accept: (id: string) =>
    request<{ status: string }>(`/jobs/${id}/accept`, { method: "POST" }),

  reject: (id: string, reason?: string) =>
    request<{ status: string }>(`/jobs/${id}/reject`, {
      method: "POST",
      body: { reason },
    }),

  bulkReject: (ids: string[], reason?: string) =>
    request<{ rejected: number }>("/jobs/bulk-reject", {
      method: "POST",
      body: { job_ids: ids, reason },
    }),

  stats: () => request<Record<string, number>>("/jobs/stats"),
};

// ============================================================
// Applications
// ============================================================

export interface Application {
  id: string;
  submission_status: string;
  submitted_at?: string;
  response_type?: string;
  user_job_status: string;
  job_title: string;
  company: string;
}

export interface ApplicationDetail {
  id: string;
  generated_cover_letter?: string;
  generated_email_subject?: string;
  generated_email_body?: string;
  submission_method: string;
  submission_target?: string;
  submission_status: string;
  submitted_at?: string;
  response_type?: string;
  notes?: string;
  job_title: string;
  company: string;
  job_url: string;
  user_job_status: string;
}

// ============================================================
// Profile sub-sections
// ============================================================

export interface Skill {
  id: string;
  name: string;
  category?: string;
  level?: string;
  years_experience?: number;
  is_primary: boolean;
}

export interface Experience {
  id: string;
  company_name: string;
  job_title: string;
  employment_type?: string;
  location?: string;
  is_remote: boolean;
  start_date?: string;
  end_date?: string;
  description?: string;
  achievements: string[];
  technologies: string[];
  managed_people: number;
}

export interface Education {
  id: string;
  institution_name: string;
  degree_type?: string;
  degree_title?: string;
  specialization?: string;
  start_date?: string;
  end_date?: string;
  mention?: string;
}

export interface Language {
  id: string;
  language_name: string;
  level?: string;
  certification_name?: string;
  certification_score?: string;
}

export interface Certification {
  id: string;
  name: string;
  issuing_org?: string;
  obtained_date?: string;
  expiry_date?: string;
  credential_url?: string;
}

export interface Project {
  id: string;
  name: string;
  description?: string;
  role?: string;
  technologies: string[];
  url_github?: string;
  url_live?: string;
  impact?: string;
  is_featured: boolean;
}

export const skills = {
  list: () => request<Skill[]>("/profile/skills"),
  create: (data: Omit<Skill, "id">) =>
    request<{ id: string }>("/profile/skills", { method: "POST", body: data }),
  update: (id: string, data: Partial<Skill>) =>
    request<{ updated: boolean }>(`/profile/skills/${id}`, { method: "PATCH", body: data }),
  delete: (id: string) =>
    request<{ deleted: boolean }>(`/profile/skills/${id}`, { method: "DELETE" }),
};

export const experiences = {
  list: () => request<Experience[]>("/profile/experiences"),
  create: (data: Omit<Experience, "id">) =>
    request<{ id: string }>("/profile/experiences", { method: "POST", body: data }),
  update: (id: string, data: Partial<Experience>) =>
    request<{ updated: boolean }>(`/profile/experiences/${id}`, { method: "PATCH", body: data }),
  delete: (id: string) =>
    request<{ deleted: boolean }>(`/profile/experiences/${id}`, { method: "DELETE" }),
};

export const educations = {
  list: () => request<Education[]>("/profile/educations"),
  create: (data: Omit<Education, "id">) =>
    request<{ id: string }>("/profile/educations", { method: "POST", body: data }),
  update: (id: string, data: Partial<Education>) =>
    request<{ updated: boolean }>(`/profile/educations/${id}`, { method: "PATCH", body: data }),
  delete: (id: string) =>
    request<{ deleted: boolean }>(`/profile/educations/${id}`, { method: "DELETE" }),
};

export const languages = {
  list: () => request<Language[]>("/profile/languages"),
  create: (data: Omit<Language, "id">) =>
    request<{ id: string }>("/profile/languages", { method: "POST", body: data }),
  update: (id: string, data: Partial<Language>) =>
    request<{ updated: boolean }>(`/profile/languages/${id}`, { method: "PATCH", body: data }),
  delete: (id: string) =>
    request<{ deleted: boolean }>(`/profile/languages/${id}`, { method: "DELETE" }),
};

export const certifications = {
  list: () => request<Certification[]>("/profile/certifications"),
  create: (data: Omit<Certification, "id">) =>
    request<{ id: string }>("/profile/certifications", { method: "POST", body: data }),
  update: (id: string, data: Partial<Certification>) =>
    request<{ updated: boolean }>(`/profile/certifications/${id}`, { method: "PATCH", body: data }),
  delete: (id: string) =>
    request<{ deleted: boolean }>(`/profile/certifications/${id}`, { method: "DELETE" }),
};

export const projects = {
  list: () => request<Project[]>("/profile/projects"),
  create: (data: Omit<Project, "id">) =>
    request<{ id: string }>("/profile/projects", { method: "POST", body: data }),
  update: (id: string, data: Partial<Project>) =>
    request<{ updated: boolean }>(`/profile/projects/${id}`, { method: "PATCH", body: data }),
  delete: (id: string) =>
    request<{ deleted: boolean }>(`/profile/projects/${id}`, { method: "DELETE" }),
};

// ============================================================
// Email Config (par utilisateur)
// ============================================================

export interface EmailConfigSmtp {
  host: string;
  port: number;
  username: string;
  from_name: string;
  from_email: string;
}

export interface EmailConfigGoogle {
  email: string;
  token_expires_at?: string;
}

export interface EmailConfig {
  configured: boolean;
  provider?: "smtp" | "google";
  smtp?: EmailConfigSmtp | null;
  google?: EmailConfigGoogle | null;
}

export interface SmtpConfigInput {
  host: string;
  port: number;
  username: string;
  password: string;
  from_name: string;
  from_email: string;
}

export const emailConfig = {
  get: () => request<EmailConfig>("/user/email-config"),

  saveSMTP: (data: SmtpConfigInput) =>
    request<{ ok: boolean }>("/user/email-config/smtp", {
      method: "PUT",
      body: data,
    }),

  testSMTP: () =>
    request<{ ok: boolean; message: string }>("/user/email-config/smtp/test", {
      method: "POST",
    }),

  testGoogle: () =>
    request<{ ok: boolean; message: string }>("/user/email-config/google/test", {
      method: "POST",
    }),

  delete: () =>
    request<{ ok: boolean }>("/user/email-config", { method: "DELETE" }),

  googleAuthUrl: () => request<{ url: string }>("/auth/google/email"),
};

// ============================================================
// Scraping
// ============================================================

export interface ScrapingRun {
  id: string;
  source_name: string;
  status: string;
  jobs_found: number;
  jobs_new: number;
  error?: string;
  started_at?: string;
  completed_at?: string;
}

export const scraping = {
  trigger: () => request<{ message: string; source: string }>("/scraping/trigger", { method: "POST" }),
  runs: () => request<{ runs: ScrapingRun[] }>("/scraping/runs"),
};

// ============================================================
// Applications
// ============================================================

export const applications = {
  list: (params?: { status?: string; page?: number }) => {
    const qs = new URLSearchParams();
    if (params?.status) qs.set("status", params.status);
    if (params?.page) qs.set("page", String(params.page));
    return request<{ items: Application[]; page: number }>(`/applications?${qs}`);
  },

  get: (id: string) => request<ApplicationDetail>(`/applications/${id}`),

  generate: (userJobId: string) =>
    request<{ application_id: string; status: string }>(`/applications/${userJobId}/generate`, {
      method: "POST",
    }),

  update: (id: string, data: Partial<ApplicationDetail>) =>
    request<{ updated: boolean }>(`/applications/${id}`, { method: "PATCH", body: data }),

  submit: (id: string) =>
    request<{ status: string }>(`/applications/${id}/submit`, { method: "POST" }),

  events: (id: string) =>
    request<{ events: Array<{ id: string; event_type: string; description?: string; created_at: string }> }>(
      `/applications/${id}/events`
    ),
};
