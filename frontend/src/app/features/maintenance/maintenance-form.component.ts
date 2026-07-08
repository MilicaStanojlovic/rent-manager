import { Component, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { MaintenanceService } from '../../core/services/maintenance.service';
import { PropertyService } from '../../core/services/property.service';
import { Property, Contract } from '../../core/models';
import { FileUploadComponent } from '../../shared/components/file-upload.component';
import { NgForm } from '@angular/forms'; 

@Component({
  selector: 'app-maintenance-form',
  standalone: true,
  imports: [CommonModule, FormsModule, RouterLink, FileUploadComponent],
  templateUrl: './maintenance-form.component.html',
  styleUrl: './maintenance-form.component.css',
})
export class MaintenanceFormComponent implements OnInit {
  properties = signal<Property[]>([]);
  contracts = signal<Contract[]>([]);

  form = {
    property_id: '',
    landlord_id: '',
    title: '',
    description: '',
    priority: 'MEDIUM',
    category: 'GENERAL',
    image_url: '',
  };
  loading = signal(false);
  error = signal('');

  constructor(
    private maintenanceService: MaintenanceService,
    private propertyService: PropertyService,
    private router: Router,
  ) {}

  ngOnInit() {
    this.propertyService.getProperties().subscribe({ next: (d) => this.properties.set(d) });
    this.propertyService.getContracts().subscribe({ next: (d) => this.contracts.set(d) });
  }

  onPropertyChange() {
    const contract = this.contracts().find(
      (c) => c.property_id === this.form.property_id && c.status === 'ACTIVE'
    );
    if (contract) {
      this.form.landlord_id = contract.landlord_id;
    } else {
      const prop = this.properties().find((p) => p.id === this.form.property_id);
      if (prop) this.form.landlord_id = prop.landlord_id;
    }
  }

  onSubmit(maintenanceForm: NgForm) {
    this.error.set('');

    if (maintenanceForm.invalid) {   
      this.error.set('Molimo popunite sva obavezna polja');
      return;
    }
    if (!this.form.landlord_id) {
      this.error.set('Nije moguće odrediti stanodavca za izabranu nekretninu');
      return;
    }

    this.loading.set(true);

    this.maintenanceService.createRequest({
      property_id: this.form.property_id,
      landlord_id: this.form.landlord_id,
      title: this.form.title,
      description: this.form.description,
      priority: this.form.priority,
      category: this.form.category,
      image_url: this.form.image_url || undefined,
    }).subscribe({
      next: () => this.router.navigate(['/maintenance']),
      error: (err) => {
        this.loading.set(false);
        this.error.set(err.error?.error || 'Greška pri prijavi kvara');
      },
    });
  }
}
