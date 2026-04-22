import { Component, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { RouterLink } from '@angular/router';
import { AuthService } from '../../core/services/auth.service';
import { PropertyService } from '../../core/services/property.service';
import { Contract, Property, User } from '../../core/models';

@Component({
  selector: 'app-contract-list',
  standalone: true,
  imports: [CommonModule, RouterLink],
  templateUrl: './contract-list.component.html',
  styleUrl: './contract-list.component.css',
})
export class ContractListComponent implements OnInit {
  contracts = signal<Contract[]>([]);
  loading = signal(true);

  private propertyMap = new Map<string, Property>();
  private tenantMap = new Map<string, User>();

  constructor(
    public auth: AuthService,
    private propertyService: PropertyService,
  ) {}

  ngOnInit() {
    // Učitaj sve paralelno
    this.propertyService.getProperties().subscribe({
      next: (data) => data.forEach(p => this.propertyMap.set(p.id, p)),
    });

    this.auth.getTenants().subscribe({
      next: (data) => data.forEach(t => this.tenantMap.set(t.id, t)),
    });

    this.propertyService.getContracts().subscribe({
      next: (data) => { this.contracts.set(data); this.loading.set(false); },
      error: () => this.loading.set(false),
    });
  }

  getPropertyName(id: string): string {
    const p = this.propertyMap.get(id);
    return p ? `${p.name} — ${p.address}` : 'Nekretnina';
  }

  getTenantName(id: string): string {
    const t = this.tenantMap.get(id);
    return t ? `${t.first_name} ${t.last_name}` : 'Podstanar';
  }

  getTenantInitials(id: string): string {
    const t = this.tenantMap.get(id);
    return t ? `${t.first_name[0]}${t.last_name[0]}` : '?';
  }

  getStatusBadge(status: string): string {
    switch (status) {
      case 'ACTIVE': return 'badge-success';
      case 'EXPIRED': return 'badge-warning';
      case 'TERMINATED': return 'badge-danger';
      case 'DRAFT': return 'badge-secondary';
      default: return 'badge-secondary';
    }
  }

  getStatusLabel(status: string): string {
    switch (status) {
      case 'ACTIVE': return 'Aktivan';
      case 'EXPIRED': return 'Istekao';
      case 'TERMINATED': return 'Raskinut';
      case 'DRAFT': return 'Nacrt';
      default: return status;
    }
  }

  terminateContract(id: string) {
    if (!confirm('Da li ste sigurni da želite da raskinete ugovor?')) return;

    this.propertyService.updateContractStatus(id, 'TERMINATED').subscribe({
      next: () => {
        this.contracts.update(list =>
          list.map(c => c.id === id ? { ...c, status: 'TERMINATED' as const } : c)
        );
      },
      error: () => alert('Greška pri raskidanju ugovora'),
    });
  }

  downloadPdf(id: string) {
    this.propertyService.downloadContractPdf(id).subscribe({
      next: (blob) => {
        const url = window.URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `ugovor-${id.slice(0, 8)}.pdf`;
        a.click();
        window.URL.revokeObjectURL(url);
      },
      error: () => alert('Greška pri generisanju PDF-a'),
    });
  }
}
