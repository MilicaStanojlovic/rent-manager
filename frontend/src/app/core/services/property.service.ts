import { Injectable } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { Property, CreatePropertyRequest, Contract, CreateContractRequest } from '../models';

@Injectable({ providedIn: 'root' })
export class PropertyService {
  constructor(private http: HttpClient) {}

  // ─── Properties ───
  getProperties() {
    return this.http.get<Property[]>('/api/properties');
  }

  getProperty(id: string) {
    return this.http.get<Property>(`/api/properties/${id}`);
  }

  createProperty(data: CreatePropertyRequest) {
    return this.http.post<Property>('/api/properties', data);
  }

  updateProperty(id: string, data: Partial<CreatePropertyRequest>) {
    return this.http.put<Property>(`/api/properties/${id}`, data);
  }

  // ─── Contracts ───
  getContracts() {
    return this.http.get<Contract[]>('/api/contracts');
  }

  getContract(id: string) {
    return this.http.get<Contract>(`/api/contracts/${id}`);
  }

  createContract(data: CreateContractRequest) {
    return this.http.post<Contract>('/api/contracts', data);
  }

  updateContractStatus(id: string, status: string) {
    return this.http.put<Contract>(`/api/contracts/${id}/status`, { status });
  }

  // ─── PDF ───
  downloadContractPdf(id: string) {
    return this.http.get(`/api/contracts/${id}/pdf`, { responseType: 'blob' });
  }
}
