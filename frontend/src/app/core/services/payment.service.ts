import { Injectable } from '@angular/core';
import { HttpClient, HttpParams } from '@angular/common/http';
import {
  Obligation, CreateObligationRequest, ObligationSummary,
  Payment, CreatePaymentRequest
} from '../models';

@Injectable({ providedIn: 'root' })
export class PaymentService {
  constructor(private http: HttpClient) {}

  // ─── Obligations ───
  getObligations(filters?: { contract_id?: string; status?: string }) {
    let params = new HttpParams();
    if (filters?.contract_id) params = params.set('contract_id', filters.contract_id);
    if (filters?.status) params = params.set('status', filters.status);
    return this.http.get<Obligation[]>('/api/obligations', { params });
  }

  getObligation(id: string) {
    return this.http.get<Obligation>(`/api/obligations/${id}`);
  }

  createObligation(data: CreateObligationRequest) {
    return this.http.post<Obligation>('/api/obligations', data);
  }

  updateObligationStatus(id: string, status: string) {
    return this.http.put<Obligation>(`/api/obligations/${id}/status`, { status });
  }

  getSummary() {
    return this.http.get<ObligationSummary>('/api/obligations/summary');
  }

  // ─── Payments ───
  getPayments(obligationId?: string) {
    let params = new HttpParams();
    if (obligationId) params = params.set('obligation_id', obligationId);
    return this.http.get<Payment[]>('/api/payments', { params });
  }

  createPayment(data: CreatePaymentRequest) {
    return this.http.post<Payment>('/api/payments', data);
  }

  // ─── Contract Sync (za automatsko generisanje obaveza) ───
  registerContract(data: {
    id: string; property_id: string; landlord_id: string; tenant_id: string;
    start_date: string; end_date: string; monthly_rent: number; payment_day?: number;
  }) {
    return this.http.post('/api/payment-sync', data);
  }
}
