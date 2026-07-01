import { invoke } from "@tauri-apps/api/core";

export interface ApiResponse<T> {
  data: T | null;
  error: string | null;
  status: number;
}

export interface ServerConfig {
  baseUrl: string;
  timeout: number;
}

const DEFAULT_CONFIG: ServerConfig = {
  baseUrl: "http://localhost:8080/api",
  timeout: 30000,
};

class ApiClient {
  private config: ServerConfig;
  private connected: boolean = false;

  constructor() {
    this.config = { ...DEFAULT_CONFIG };
  }

  async updateConfig(config: Partial<ServerConfig>) {
    this.config = { ...this.config, ...config };
    await this.checkConnection();
  }

  getConfig(): ServerConfig {
    return { ...this.config };
  }

  isConnected(): boolean {
    return this.connected;
  }

  async checkConnection(): Promise<boolean> {
    try {
      const response = await fetch(`${this.config.baseUrl}/settings`, {
        method: "GET",
        signal: AbortSignal.timeout(5000),
      });
      this.connected = response.ok;
      return this.connected;
    } catch {
      this.connected = false;
      return false;
    }
  }

  private async request<T>(
    endpoint: string,
    options: RequestInit = {}
  ): Promise<ApiResponse<T>> {
    try {
      const url = `${this.config.baseUrl}${endpoint}`;
      const controller = new AbortController();
      const timeoutId = setTimeout(
        () => controller.abort(),
        this.config.timeout
      );

      const response = await fetch(url, {
        ...options,
        signal: controller.signal,
        headers: {
          "Content-Type": "application/json",
          ...options.headers,
        },
      });

      clearTimeout(timeoutId);

      if (!response.ok) {
        const errorText = await response.text();
        return {
          data: null,
          error: errorText || `HTTP ${response.status}`,
          status: response.status,
        };
      }

      const data = await response.json();
      return { data, error: null, status: response.status };
    } catch (error) {
      return {
        data: null,
        error: error instanceof Error ? error.message : "Unknown error",
        status: 0,
      };
    }
  }

  async get<T>(endpoint: string): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, { method: "GET" });
  }

  async post<T>(endpoint: string, body?: unknown): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, {
      method: "POST",
      body: body ? JSON.stringify(body) : undefined,
    });
  }

  async put<T>(endpoint: string, body?: unknown): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, {
      method: "PUT",
      body: body ? JSON.stringify(body) : undefined,
    });
  }

  async delete<T>(endpoint: string): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, { method: "DELETE" });
  }
}

export const apiClient = new ApiClient();
