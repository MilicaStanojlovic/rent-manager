import { Component, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { RouterLink } from '@angular/router';
import { AuthService } from '../../core/services/auth.service';
import { PropertyService } from '../../core/services/property.service';
import { PaymentService } from '../../core/services/payment.service';
import { MaintenanceService } from '../../core/services/maintenance.service';
import { Property, Contract, ObligationSummary, MaintenanceRequest } from '../../core/models';

@Component({
  selector: 'app-dashboard',
  standalone: true,
  imports: [CommonModule, RouterLink],
  templateUrl: './dashboard.component.html',
  styleUrl: './dashboard.component.css',
})
export class DashboardComponent implements OnInit {
  properties = signal<Property[]>([]);
  contracts = signal<Contract[]>([]);
  summary = signal<ObligationSummary | null>(null);
  maintenanceRequests = signal<MaintenanceRequest[]>([]);

  constructor(
    public auth: AuthService,
    private propertyService: PropertyService,
    private paymentService: PaymentService,
    private maintenanceService: MaintenanceService,
  ) {}

  ngOnInit() {
    this.propertyService.getProperties().subscribe({ next: (d) => this.properties.set(d), error: () => {} });
    this.propertyService.getContracts().subscribe({ next: (d) => this.contracts.set(d), error: () => {} });
    this.paymentService.getSummary().subscribe({ next: (d) => this.summary.set(d), error: () => {} });
    this.maintenanceService.getRequests().subscribe({ next: (d) => this.maintenanceRequests.set(d), error: () => {} });
  }

  activeContracts(): number {
    return this.contracts().filter(c => c.status === 'ACTIVE').length;
  }

  openMaintenance(): number {
    return this.maintenanceRequests().filter(m => m.status === 'REPORTED' || m.status === 'IN_PROGRESS').length;
  }

  getStatusBadge(status: string): string {
    switch (status) {
      case 'REPORTED': return 'badge-warning';
      case 'IN_PROGRESS': return 'badge-info';
      case 'RESOLVED': return 'badge-success';
      default: return 'badge-secondary';
    }
  }

  getStatusLabel(status: string): string {
    switch (status) {
      case 'REPORTED': return 'Prijavljeno';
      case 'IN_PROGRESS': return 'U obradi';
      case 'RESOLVED': return 'Rešeno';
      case 'CLOSED': return 'Zatvoreno';
      default: return status;
    }
  }
}
