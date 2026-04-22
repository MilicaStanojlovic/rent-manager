import { Component, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import {
  AnalyticsService, AnalyticsOverview, MonthlyBreakdown,
  PropertyAnalytics, OverdueItem, PaymentMethodStat
} from '../../core/services/analytics.service';

@Component({
  selector: 'app-analytics',
  standalone: true,
  imports: [CommonModule, FormsModule],
  templateUrl: './analytics.component.html',
  styleUrl: './analytics.component.css',
})
export class AnalyticsComponent implements OnInit {
  overview = signal<AnalyticsOverview | null>(null);
  monthly = signal<MonthlyBreakdown[]>([]);
  byProperty = signal<PropertyAnalytics[]>([]);
  overdueItems = signal<OverdueItem[]>([]);
  paymentMethods = signal<PaymentMethodStat[]>([]);

  selectedYear = new Date().getFullYear();
  years = Array.from({ length: 5 }, (_, i) => new Date().getFullYear() - i);

  constructor(private analyticsService: AnalyticsService) {}

  ngOnInit() {
    this.analyticsService.getOverview().subscribe({ next: (d) => this.overview.set(d), error: () => {} });
    this.loadMonthly();
    this.analyticsService.getByProperty().subscribe({ next: (d) => this.byProperty.set(d), error: () => {} });
    this.analyticsService.getOverdueReport().subscribe({ next: (d) => this.overdueItems.set(d), error: () => {} });
    this.analyticsService.getPaymentMethods().subscribe({ next: (d) => this.paymentMethods.set(d), error: () => {} });
  }

  loadMonthly() {
    this.analyticsService.getMonthly(this.selectedYear).subscribe({
      next: (d) => this.monthly.set(d),
      error: () => {},
    });
  }

  maxMonthlyAmount(): number {
    return Math.max(...this.monthly().map(m => m.total_amount), 1);
  }

  getBarWidth(amount: number, max: number): number {
    return max > 0 ? (amount / max) * 100 : 0;
  }

  getMonthName(month: number): string {
    const names = ['', 'Jan', 'Feb', 'Mar', 'Apr', 'Maj', 'Jun', 'Jul', 'Avg', 'Sep', 'Okt', 'Nov', 'Dec'];
    return names[month] || '';
  }

  getMethodIcon(method: string | null): string {
    switch (method) {
      case 'TRANSFER': return 'account_balance';
      case 'CASH': return 'payments';
      case 'CARD': return 'credit_card';
      default: return 'help_outline';
    }
  }

  getMethodName(method: string | null): string {
    switch (method) {
      case 'TRANSFER': return 'Prenos';
      case 'CASH': return 'Gotovina';
      case 'CARD': return 'Kartica';
      default: return 'Ostalo';
    }
  }
}
