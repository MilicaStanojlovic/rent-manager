import { Component, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { PropertyService } from '../../core/services/property.service';

@Component({
  selector: 'app-property-form',
  standalone: true,
  imports: [CommonModule, FormsModule, RouterLink],
  templateUrl: './property-form.component.html',
  styleUrl: './property-form.component.css',
})
export class PropertyFormComponent {
  form = {
    name: '',
    address: '',
    city: '',
    property_type: 'APARTMENT',
    size_sqm: null as number | null,
    rooms: null as number | null,
    description: '',
  };
  loading = signal(false);
  error = signal('');

  constructor(private propertyService: PropertyService, private router: Router) {}

  onSubmit() {
    this.error.set('');
    this.loading.set(true);

    const data = {
      ...this.form,
      size_sqm: this.form.size_sqm || undefined,
      rooms: this.form.rooms || undefined,
      description: this.form.description || undefined,
    };

    this.propertyService.createProperty(data).subscribe({
      next: () => this.router.navigate(['/properties']),
      error: (err) => {
        this.loading.set(false);
        this.error.set(err.error?.error || 'Greška pri čuvanju');
      },
    });
  }
}
