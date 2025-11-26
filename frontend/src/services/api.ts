import axios from 'axios';

const API_BASE_URL = 'http://localhost:8080/api/v1';

export interface Scan {
  id: number;
  target: string;
  status: string;
  progress: number;
  agent: string;
}

export interface Stats {
  total_scans: number;
  critical_findings: number;
  assets_protected: number;
  resolved_issues: number;
}

export interface ApiStatus {
  status: string;
  agents: {
    discovery: string;
    recon: string;
    attack: string;
    verification: string;
    reporting: string;
  };
}

const api = axios.create({
  baseURL: API_BASE_URL,
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
});

export const apiService = {
  // Get API status
  getStatus: async (): Promise<ApiStatus> => {
    const response = await api.get('/status');
    return response.data;
  },

  // Get all scans
  getScans: async (): Promise<Scan[]> => {
    const response = await api.get('/scans');
    return response.data.scans;
  },

  // Get stats
  getStats: async (): Promise<Stats> => {
    const response = await api.get('/stats');
    return response.data;
  },

  // Health check
  healthCheck: async (): Promise<boolean> => {
    try {
      const response = await axios.get('http://localhost:8080/health');
      return response.data.status === 'healthy';
    } catch {
      return false;
    }
  },
};

export default apiService;