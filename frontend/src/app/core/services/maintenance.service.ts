import { Injectable } from '@angular/core';
import { HttpClient, HttpParams } from '@angular/common/http';
import {
  MaintenanceRequest, CreateMaintenanceRequest, StatusHistory
} from '../models';

@Injectable({ providedIn: 'root' })
export class MaintenanceService {
  constructor(private http: HttpClient) {}

  getRequests(filters?: { property_id?: string; status?: string; priority?: string }) {
    let params = new HttpParams();
    if (filters?.property_id) params = params.set('property_id', filters.property_id);
    if (filters?.status) params = params.set('status', filters.status);
    if (filters?.priority) params = params.set('priority', filters.priority);
    return this.http.get<MaintenanceRequest[]>('/api/maintenance', { params });
  }

  getRequest(id: string) {
    return this.http.get<MaintenanceRequest>(`/api/maintenance/${id}`);
  }

  createRequest(data: CreateMaintenanceRequest) {
    return this.http.post<MaintenanceRequest>('/api/maintenance', data);
  }

  updateStatus(id: string, status: string, note?: string) {
    return this.http.put<MaintenanceRequest>(`/api/maintenance/${id}/status`, { status, note });
  }

  getStatusHistory(id: string) {
    return this.http.get<StatusHistory[]>(`/api/maintenance/${id}/history`);
  }
}
