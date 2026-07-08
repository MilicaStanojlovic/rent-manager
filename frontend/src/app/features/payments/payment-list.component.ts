import { Component, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { AuthService } from '../../core/services/auth.service';
import { PaymentService } from '../../core/services/payment.service';
import { Obligation, ObligationSummary,Payment  } from '../../core/models';
import { FileUploadComponent } from '../../shared/components/file-upload.component';

@Component({
  selector: 'app-payment-list',
  standalone: true,
  imports: [CommonModule, FormsModule, FileUploadComponent],
  templateUrl: './payment-list.component.html',
  styleUrl: './payment-list.component.css',
})
export class PaymentListComponent implements OnInit {
  obligations = signal<Obligation[]>([]);
  payments = signal<Payment[]>([]); 
  summary = signal<ObligationSummary | null>(null);
  loading = signal(true);
  statusFilter = '';

  payingObligation = signal<Obligation | null>(null);
  payForm = { amount: 0, payment_date: '', payment_method: 'TRANSFER', note: '', proof_url: '' };
  payLoading = signal(false);
  payError = signal('');
  previewImage = signal<string | null>(null); 
  
  constructor(public auth: AuthService, private paymentService: PaymentService) {}

  ngOnInit() {
    this.loadObligations();
    this.loadPayments();
    this.paymentService.getSummary().subscribe({ next: (d) => this.summary.set(d) });
  }

  loadObligations() {
    this.loading.set(true);
    const filters = this.statusFilter ? { status: this.statusFilter } : undefined;
    this.paymentService.getObligations(filters).subscribe({
      next: (d) => { this.obligations.set(d); this.loading.set(false); },
      error: () => this.loading.set(false),
    });
  }

   loadPayments() {   // ← novo
    this.paymentService.getPayments().subscribe({
      next: (d) => this.payments.set(d),
    });
  }

  getProofImage(obligationId: string): string | null {
    const payment = this.payments()
      .filter(p => p.obligation_id === obligationId && p.proof_url)
      .sort((a, b) => b.created_at.localeCompare(a.created_at))[0];

    if (!payment?.proof_url) return null;

    const isImage = /\.(jpe?g|png|webp|gif)$/i.test(payment.proof_url);
    return isImage ? payment.proof_url : null;
  }

  openPreview(url: string, event: Event) {   
    event.stopPropagation();
    this.previewImage.set(url);
  }

  closePreview() {  
    this.previewImage.set(null);
  }
  getStatusBadge(s: string): string {
    switch (s) {
      case 'PAID': return 'badge-success';
      case 'PENDING': return 'badge-warning';
      case 'OVERDUE': return 'badge-danger';
      default: return 'badge-info';
    }
  }

  getStatusLabel(s: string): string {
    switch (s) {
      case 'PAID': return 'Plaćeno';
      case 'PENDING': return 'Na čekanju';
      case 'OVERDUE': return 'Zakasnelo';
      case 'PARTIALLY_PAID': return 'Delimično';
      default: return s;
    }
  }

  getTypeLabel(t: string): string {
    switch (t) {
      case 'RENT': return 'Kirija';
      case 'UTILITIES': return 'Režije';
      case 'OTHER': return 'Ostalo';
      default: return t;
    }
  }

  openPayment(o: Obligation) {
    this.payingObligation.set(o);
    this.payForm = {
      amount: o.amount,
      payment_date: new Date().toISOString().slice(0, 10),
      payment_method: 'TRANSFER',
      note: '',
      proof_url: '',
    };
    this.payError.set('');
  }

  closePayment() {
    this.payingObligation.set(null);
  }

  submitPayment() {
    const obl = this.payingObligation();
    if (!obl) return;
    this.payError.set('');
    this.payLoading.set(true);

    this.paymentService.createPayment({
      obligation_id: obl.id,
      amount: this.payForm.amount,
      payment_date: this.payForm.payment_date,
      payment_method: this.payForm.payment_method,
      note: this.payForm.note || undefined,
      proof_url: this.payForm.proof_url || undefined,
    }).subscribe({
      next: () => {
        this.payLoading.set(false);
        this.closePayment();
        this.loadObligations();
        this.loadPayments();
        this.paymentService.getSummary().subscribe({ next: (d) => this.summary.set(d) });
      },
      error: (err) => {
        this.payLoading.set(false);
        this.payError.set(err.error?.error || 'Greška');
      },
    });
  }
}
