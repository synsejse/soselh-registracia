/** A session joined with its field. Dates are YYYY-MM-DD, times HH:MM. */
export interface SessionInfo {
  id: number;
  field_id: number;
  field_code: string;
  field_name: string;
  session_date: string;
  start_time: string;
  end_time: string;
  max_capacity: number;
  turnus: number;
}

export interface Session extends SessionInfo {
  available_spots: number;
}

export interface AdminSession extends SessionInfo {
  confirmed_count: number;
  pending_count: number;
}

export interface Field {
  id: number;
  code: string;
  name: string;
}

export interface FieldRequest {
  code: string;
  name: string;
}

export interface SessionRequest {
  field_id: number;
  turnus: number;
  session_date: string;
  start_time: string;
  end_time: string;
  max_capacity: number;
}

export interface CreateRegistrationRequest {
  session_id: number;
  student_first_name: string;
  student_last_name: string;
  guardian_first_name: string;
  guardian_last_name: string;
  guardian_phone: string;
  guardian_email: string;
}

export interface RegistrationResponse {
  id: number;
  session: SessionInfo;
  student_first_name: string;
  student_last_name: string;
  guardian_first_name: string;
  guardian_last_name: string;
  guardian_phone: string;
  guardian_email: string;
  confirmed: boolean;
  created_at: string;
}

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
  }
}

/** Reads `{ "error": "..." }` from an error response, if the server sent one */
async function serverMessage(response: Response): Promise<string | null> {
  try {
    const body = await response.clone().json();
    return typeof body?.error === "string" ? body.error : null;
  } catch {
    return null;
  }
}

async function handleResponse<T>(response: Response): Promise<T> {
  if (!response.ok) {
    const message = await serverMessage(response);
    if (message) {
      throw new ApiError(response.status, message);
    }
    if (response.status === 401) {
      throw new ApiError(response.status, "Nie ste prihlásený. Obnovte stránku a prihláste sa znova.");
    }
    if (response.status === 412) {
      throw new ApiError(
        response.status,
        "Prihlasovanie nie je momentálne povolené",
      );
    }
    if (response.status === 409) {
      throw new ApiError(response.status, "Tento termín je už plný");
    }
    if (response.status === 404) {
      throw new ApiError(response.status, "Termín nebol nájdený");
    }
    throw new ApiError(response.status, response.statusText);
  }
  const text = await response.text();
  return text ? JSON.parse(text) : ({} as T);
}

function jsonRequest(method: string, body: unknown): RequestInit {
  return {
    method,
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  };
}

export const api = {
  async getSessions(): Promise<Session[]> {
    const res = await fetch("/api/sessions");
    return handleResponse<Session[]>(res);
  },

  async createRegistration(data: CreateRegistrationRequest): Promise<number> {
    const res = await fetch("/api/register", jsonRequest("POST", data));
    return handleResponse<number>(res);
  },

  async getRegistrationStatus(): Promise<boolean> {
    const res = await fetch("/api/status");
    return handleResponse<boolean>(res);
  },

  admin: {
    async login(password: string): Promise<void> {
      const res = await fetch("/api/admin/login", jsonRequest("POST", { password }));
      if (!res.ok) {
        throw new ApiError(res.status, "Nesprávne heslo");
      }
    },

    async logout(): Promise<void> {
      const res = await fetch("/api/admin/logout", {
        method: "POST",
      });
      return handleResponse<void>(res);
    },

    async checkAuth(): Promise<boolean> {
      const res = await fetch("/api/admin/check");
      return handleResponse<boolean>(res);
    },

    async getRegistrations(): Promise<RegistrationResponse[]> {
      const res = await fetch("/api/admin/registrations");
      return handleResponse<RegistrationResponse[]>(res);
    },

    async confirmRegistration(id: number): Promise<void> {
      const res = await fetch(`/api/admin/registrations/${id}/confirm`, {
        method: "POST",
      });
      if (!res.ok) throw new ApiError(res.status, "Nepodarilo sa potvrdiť registráciu");
    },

    async deleteRegistration(id: number): Promise<void> {
      const res = await fetch(`/api/admin/registrations/${id}`, {
        method: "DELETE",
      });
      if (!res.ok) throw new ApiError(res.status, "Nepodarilo sa zmazať registráciu");
    },

    /** Deletes every registration (start of a new school year). Returns how many were deleted. */
    async deleteAllRegistrations(): Promise<number> {
      const res = await fetch("/api/admin/registrations", { method: "DELETE" });
      return handleResponse<number>(res);
    },

    async toggleRegistration(): Promise<boolean> {
      const res = await fetch("/api/admin/toggle", {
        method: "POST",
      });
      return handleResponse<boolean>(res);
    },

    async getFields(): Promise<Field[]> {
      return handleResponse<Field[]>(await fetch("/api/admin/fields"));
    },

    async createField(data: FieldRequest): Promise<void> {
      await handleResponse<void>(await fetch("/api/admin/fields", jsonRequest("POST", data)));
    },

    async updateField(id: number, data: FieldRequest): Promise<void> {
      await handleResponse<void>(await fetch(`/api/admin/fields/${id}`, jsonRequest("PUT", data)));
    },

    async deleteField(id: number): Promise<void> {
      await handleResponse<void>(await fetch(`/api/admin/fields/${id}`, { method: "DELETE" }));
    },

    async getSessions(): Promise<AdminSession[]> {
      return handleResponse<AdminSession[]>(await fetch("/api/admin/sessions"));
    },

    async createSession(data: SessionRequest): Promise<void> {
      await handleResponse<void>(await fetch("/api/admin/sessions", jsonRequest("POST", data)));
    },

    async updateSession(id: number, data: SessionRequest): Promise<void> {
      await handleResponse<void>(await fetch(`/api/admin/sessions/${id}`, jsonRequest("PUT", data)));
    },

    async deleteSession(id: number): Promise<void> {
      await handleResponse<void>(await fetch(`/api/admin/sessions/${id}`, { method: "DELETE" }));
    },

    async changePassword(currentPassword: string, newPassword: string): Promise<void> {
      const res = await fetch(
        "/api/admin/password",
        jsonRequest("POST", { current_password: currentPassword, new_password: newPassword }),
      );
      await handleResponse<void>(res);
    },
  },
};
