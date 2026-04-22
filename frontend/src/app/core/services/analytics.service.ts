import { Injectable } from '@angular/core';
import { HttpClient, HttpParams } from '@angular/common/http';

export interface AnalyticsOverview {
  total_contracts: number;
  active_contracts: number;
  total_obligations: number;
  total_revenue: number;
  collected_revenue: number;
  outstanding_amount: number;
  collection_rate: number;
  overdue_count: number;
  overdue_amount: number;
  total_payments: number;
  avg_payment_amount: number;
}

export interface MonthlyBreakdown {
  year: number;
  month: number;
  total_obligations: number;
  total_amount: number;
  paid_amount: number;
  overdue_count: number;
  payment_count: number;
}

export interface PropertyAnalytics {
  contract_id: string;
  total_obligations: number;
  total_amount: number;
  paid_amount: number;
  overdue_count: number;
  collection_rate: number;
}

export interface OverdueItem {
  id: string;
  contract_id: string;
  tenant_id: string;
  amount: number;
  due_date: string;
  days_overdue: number;
  obligation_type: string;
}

export interface PaymentMethodStat {
  payment_method: string | null;
  count: number;
  total_amount: number;
}

@Injectable({ providedIn: 'root' })
export class AnalyticsService {
  constructor(private http: HttpClient) {}

  getOverview() {
    return this.http.get<AnalyticsOverview>('/api/analytics/overview');
  }

  getMonthly(year?: number) {
    let params = new HttpParams();
    if (year) params = params.set('year', year.toString());
    return this.http.get<MonthlyBreakdown[]>('/api/analytics/monthly', { params });
  }

  getByProperty() {
    return this.http.get<PropertyAnalytics[]>('/api/analytics/by-property');
  }

  getOverdueReport() {
    return this.http.get<OverdueItem[]>('/api/analytics/overdue-report');
  }

  getPaymentMethods() {
    return this.http.get<PaymentMethodStat[]>('/api/analytics/payment-methods');
  }
}
