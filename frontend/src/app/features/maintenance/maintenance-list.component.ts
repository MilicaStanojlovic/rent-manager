import { Component, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { AuthService } from '../../core/services/auth.service';
import { MaintenanceService } from '../../core/services/maintenance.service';
import { MaintenanceRequest } from '../../core/models';

@Component({
  selector: 'app-maintenance-list',
  standalone: true,
  imports: [CommonModule, FormsModule, RouterLink],
  templateUrl: './maintenance-list.component.html',
  styleUrl: './maintenance-list.component.css',
})
export class MaintenanceListComponent implements OnInit {
  requests = signal<MaintenanceRequest[]>([]);
  loading = signal(true);
  statusFilter = '';
  priorityFilter = '';

  previewImage = signal<string | null>(null);

  constructor(public auth: AuthService, private maintenanceService: MaintenanceService) {}

  ngOnInit() { this.load(); }

  load() {
    this.loading.set(true);
    const filters: any = {};
    if (this.statusFilter) filters.status = this.statusFilter;
    if (this.priorityFilter) filters.priority = this.priorityFilter;
    this.maintenanceService.getRequests(filters).subscribe({
      next: (d) => { this.requests.set(d); this.loading.set(false); },
      error: () => this.loading.set(false),
    });
  }

  openPreview(url: string, event: Event) {
    event.stopPropagation();
    this.previewImage.set(url);
  }

  closePreview() {
    this.previewImage.set(null);
  }

  getPriorityBadge(p: string): string {
    switch (p) {
      case 'URGENT': return 'badge-danger';
      case 'HIGH': return 'badge-warning';
      case 'MEDIUM': return 'badge-info';
      default: return 'badge-secondary';
    }
  }

  getPriorityLabel(p: string): string {
    switch (p) {
      case 'URGENT': return 'Hitan';
      case 'HIGH': return 'Visok';
      case 'MEDIUM': return 'Srednji';
      case 'LOW': return 'Nizak';
      default: return p;
    }
  }

  getStatusBadge(s: string): string {
    switch (s) {
      case 'REPORTED': return 'badge-warning';
      case 'IN_PROGRESS': return 'badge-info';
      case 'RESOLVED': return 'badge-success';
      default: return 'badge-secondary';
    }
  }

  getStatusLabel(s: string): string {
    switch (s) {
      case 'REPORTED': return 'Prijavljeno';
      case 'IN_PROGRESS': return 'U obradi';
      case 'RESOLVED': return 'Rešeno';
      case 'CLOSED': return 'Zatvoreno';
      default: return s;
    }
  }

  getCategoryLabel(c: string | undefined): string {
    switch (c) {
      case 'PLUMBING': return 'Vodovod';
      case 'ELECTRICAL': return 'Elektrika';
      case 'HVAC': return 'Grejanje/Hlađenje';
      case 'GENERAL': return 'Opšte';
      case 'OTHER': return 'Ostalo';
      default: return c || 'Opšte';
    }
  }

  updateStatus(id: string, status: string) {
    this.maintenanceService.updateStatus(id, status).subscribe({
      next: () => this.load(),
      error: () => alert('Greška pri promeni statusa'),
    });
  }
}
