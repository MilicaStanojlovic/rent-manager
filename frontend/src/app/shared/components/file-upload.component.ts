import { Component, EventEmitter, Input, Output, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { UploadService, UploadResponse } from '../../core/services/upload.service';

@Component({
  selector: 'app-file-upload',
  standalone: true,
  imports: [CommonModule],
  template: `
    <div class="upload-area" (click)="fileInput.click()" (dragover)="onDragOver($event)" (drop)="onDrop($event)">
      <input #fileInput type="file" [accept]="accept" (change)="onFileSelected($event)" hidden>

      @if (uploading()) {
        <div class="upload-status">
          <span class="spinner"></span>
          <span>Otpremanje...</span>
        </div>
      } @else if (uploadedUrl()) {
        <div class="upload-success">
          <span class="material-icons-outlined" style="color:var(--success)">check_circle</span>
          <span>{{ uploadedName() }}</span>
          <button class="btn btn-sm btn-secondary" (click)="clear($event)">Ukloni</button>
        </div>
      } @else {
        <div class="upload-prompt">
          <span class="material-icons-outlined">cloud_upload</span>
          <span>{{ label }}</span>
          <span class="upload-hint">Kliknite ili prevucite fajl (max 10MB)</span>
        </div>
      }

      @if (error()) {
        <div class="upload-error">{{ error() }}</div>
      }
    </div>
  `,
  styles: [`
    .upload-area {
      border: 2px dashed var(--border);
      border-radius: var(--radius);
      padding: 1.25rem;
      text-align: center;
      cursor: pointer;
      transition: border-color 0.15s, background 0.15s;
    }
    .upload-area:hover {
      border-color: var(--primary);
      background: var(--primary-light);
    }
    .upload-prompt {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 0.25rem;
      color: var(--text-muted);
    }
    .upload-prompt .material-icons-outlined { font-size: 2rem; }
    .upload-hint { font-size: 0.75rem; }
    .upload-status {
      display: flex;
      align-items: center;
      justify-content: center;
      gap: 0.5rem;
    }
    .upload-success {
      display: flex;
      align-items: center;
      justify-content: center;
      gap: 0.5rem;
      font-size: 0.875rem;
    }
    .upload-error {
      color: var(--danger);
      font-size: 0.75rem;
      margin-top: 0.5rem;
    }
  `],
})
export class FileUploadComponent {
  @Input() label = 'Dodaj sliku ili dokument';
  @Input() accept = 'image/jpeg,image/png,image/webp,application/pdf';
  @Output() uploaded = new EventEmitter<string>();
  @Output() removed = new EventEmitter<void>();

  uploading = signal(false);
  uploadedUrl = signal('');
  uploadedName = signal('');
  error = signal('');

  constructor(private uploadService: UploadService) {}

  onFileSelected(event: Event) {
    const input = event.target as HTMLInputElement;
    if (input.files?.length) {
      this.uploadFile(input.files[0]);
    }
  }

  onDragOver(event: DragEvent) {
    event.preventDefault();
    event.stopPropagation();
  }

  onDrop(event: DragEvent) {
    event.preventDefault();
    event.stopPropagation();
    if (event.dataTransfer?.files.length) {
      this.uploadFile(event.dataTransfer.files[0]);
    }
  }

  uploadFile(file: File) {
    if (file.size > 10 * 1024 * 1024) {
      this.error.set('Fajl je prevelik (max 10MB)');
      return;
    }

    this.error.set('');
    this.uploading.set(true);

    this.uploadService.upload(file).subscribe({
      next: (res) => {
        this.uploading.set(false);
        this.uploadedUrl.set(res.url);
        this.uploadedName.set(res.original_name);
        this.uploaded.emit(res.url);
      },
      error: (err) => {
        this.uploading.set(false);
        this.error.set(err.error?.error || 'Greška pri otpremanju');
      },
    });
  }

  clear(event: Event) {
    event.stopPropagation();
    this.uploadedUrl.set('');
    this.uploadedName.set('');
    this.removed.emit();
  }
}
