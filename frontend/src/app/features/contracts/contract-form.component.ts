import { Component, HostListener, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { PropertyService } from '../../core/services/property.service';
import { PaymentService } from '../../core/services/payment.service';
import { AuthService } from '../../core/services/auth.service';
import { Property, User } from '../../core/models';
import { MessageService } from '../../core/services/message.service';

@Component({
  selector: 'app-contract-form',
  standalone: true,
  imports: [CommonModule, FormsModule, RouterLink],
  templateUrl: './contract-form.component.html',
  styleUrl: './contract-form.component.css',
})
export class ContractFormComponent implements OnInit {
  properties = signal<Property[]>([]);
  allTenants = signal<User[]>([]);
  filteredTenants = signal<User[]>([]);
  selectedTenant = signal<User | null>(null);
  tenantsLoading = signal(false);

  tenantSearch = '';
  showDropdown = false;

  form = {
    property_id: '',
    tenant_id: '',
    start_date: '',
    end_date: '',
    monthly_rent: 0,
    deposit: 0,
    notes: '',
    payment_day: 1,
  };
  loading = signal(false);
  error = signal('');
  dateError = signal('');

  constructor(
    private propertyService: PropertyService,
    private paymentService: PaymentService,
    private messageService: MessageService,
    private auth: AuthService,
    private router: Router,
  ) {}

  ngOnInit() {
    this.propertyService.getProperties().subscribe({
      next: (data) => this.properties.set(data),
    });
    // Učitaj sve podstanare odmah
    this.tenantsLoading.set(true);
    this.auth.getTenants().subscribe({
      next: (data) => {
        this.allTenants.set(data);
        this.filteredTenants.set(data);
        this.tenantsLoading.set(false);
      },
      error: () => this.tenantsLoading.set(false),
    });
  }

  validateDates(): boolean {
    this.dateError.set('');

    if (!this.form.start_date || !this.form.end_date) {
      return true; // required atribut u HTML-u već hvata prazna polja
    }

    const today = new Date();
    today.setHours(0, 0, 0, 0);

    const start = new Date(this.form.start_date);
    const end = new Date(this.form.end_date);

    if (start < today) {
      this.dateError.set('Datum početka mora biti u budućnosti (danas ili kasnije).');
      return false;
    }

    if (end <= start) {
      this.dateError.set('Datum kraja mora biti posle datuma početka.');
      return false;
    }

    return true;
  }

  onTenantSearch() {
    const q = this.tenantSearch.toLowerCase().trim();
    if (!q) {
      this.filteredTenants.set(this.allTenants());
      return;
    }
    this.filteredTenants.set(
      this.allTenants().filter(t =>
        t.first_name.toLowerCase().includes(q) ||
        t.last_name.toLowerCase().includes(q) ||
        t.email.toLowerCase().includes(q) ||
        `${t.first_name} ${t.last_name}`.toLowerCase().includes(q)
      )
    );
  }

  selectTenant(tenant: User) {
    this.selectedTenant.set(tenant);
    this.form.tenant_id = tenant.id;
    this.showDropdown = false;
    this.tenantSearch = '';
  }

  clearTenant() {
    this.selectedTenant.set(null);
    this.form.tenant_id = '';
    this.tenantSearch = '';
    this.filteredTenants.set(this.allTenants());
  }

  @HostListener('document:click', ['$event'])
  onDocumentClick(event: Event) {
    const target = event.target as HTMLElement;
    if (!target.closest('.tenant-picker')) {
      this.showDropdown = false;
    }
  }

  onSubmit() {
    this.error.set('');

    if (!this.form.tenant_id) {
      this.error.set('Morate izabrati podstanara');
      return;
    }

    if (!this.validateDates()) {   
      return;
    }

    if (this.form.monthly_rent <= 0) {                    
      this.error.set('Mesečna kirija mora biti veća od 0');
      return;
    }

    if (this.form.deposit <= 0) {                          
      this.error.set('Depozit mora biti veći od 0');
      return;
    }

    this.loading.set(true);

    const data = {
      ...this.form,
      notes: this.form.notes || undefined,
    };

    this.propertyService.createContract(data).subscribe({
      next: (contract: any) => {
        this.paymentService.registerContract({
          id: contract.id,
          property_id: contract.property_id,
          landlord_id: contract.landlord_id,
          tenant_id: contract.tenant_id,
          start_date: contract.start_date,
          end_date: contract.end_date,
          monthly_rent: contract.monthly_rent,
          payment_day: this.form.payment_day,
        }).subscribe({
          next: () => {
            // Automatski kreiraj konverzaciju za ovaj ugovor
            this.messageService.createConversation({
              contract_id: contract.id,
              landlord_id: contract.landlord_id,
              tenant_id: contract.tenant_id,
              subject: `Ugovor - ${contract.monthly_rent} RSD`,
            }).subscribe({
              next: () => this.router.navigate(['/contracts']),
              error: () => this.router.navigate(['/contracts']),
            });
          },
          error: () => this.router.navigate(['/contracts']),
        });
    //     this.paymentService.registerContract({
    //       id: contract.id,
    //       property_id: contract.property_id,
    //       landlord_id: contract.landlord_id,
    //       tenant_id: contract.tenant_id,
    //       start_date: contract.start_date,
    //       end_date: contract.end_date,
    //       monthly_rent: contract.monthly_rent,
    //       payment_day: this.form.payment_day,
    //     }).subscribe({
    //       next: () => this.router.navigate(['/contracts']),
    //       error: () => {
    //         console.warn('Contract sync with payments service failed');
    //         this.router.navigate(['/contracts']);
    //       },
    //     });
      },
      error: (err) => {
        this.loading.set(false);
        this.error.set(err.error?.error || 'Greška pri kreiranju ugovora');
      },
    });
  }
}
