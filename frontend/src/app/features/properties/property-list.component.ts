import { Component, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { RouterLink } from '@angular/router';
import { AuthService } from '../../core/services/auth.service';
import { PropertyService } from '../../core/services/property.service';
import { Property } from '../../core/models';

@Component({
  selector: 'app-property-list',
  standalone: true,
  imports: [CommonModule, RouterLink],
  templateUrl: './property-list.component.html',
  styleUrl: './property-list.component.css',
})
export class PropertyListComponent implements OnInit {
  properties = signal<Property[]>([]);
  loading = signal(true);

  previewImage = signal<string | null>(null);

  openPreview(url: string, event: Event) {
    event.stopPropagation();
    this.previewImage.set(url);
  }

  closePreview() {
    this.previewImage.set(null);
  }
  constructor(public auth: AuthService, private propertyService: PropertyService) {}

  ngOnInit() {
    this.propertyService.getProperties().subscribe({
      next: (data) => { this.properties.set(data); this.loading.set(false); },
      error: () => this.loading.set(false),
    });
  }

  getTypeLabel(type: string): string {
    switch (type) {
      case 'APARTMENT': return 'Stan';
      case 'HOUSE': return 'Kuća';
      case 'STUDIO': return 'Garsonjera';
      case 'COMMERCIAL': return 'Poslovni prostor';
      default: return type;
    }
  }
}
