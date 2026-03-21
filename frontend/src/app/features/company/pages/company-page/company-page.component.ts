import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { readTransportErrorMessage } from '../../../../core/services/transport-error';
import { CompanyDesktopService } from '../../services/company-desktop.service';

@Component({
  selector: 'app-company-page',
  imports: [ReactiveFormsModule],
  templateUrl: './company-page.component.html',
  styleUrl: './company-page.component.css',
})
export class CompanyPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly companyDesktopService = inject(CompanyDesktopService);

  protected readonly loading = signal(true);
  protected readonly errorMessage = signal('');
  protected readonly successMessage = signal('');

  protected readonly form = this.formBuilder.group({
    legalName: this.formBuilder.nonNullable.control(''),
    registrationNumber: this.formBuilder.nonNullable.control(''),
    taxIdentifier: this.formBuilder.nonNullable.control(''),
    address: this.formBuilder.nonNullable.control(''),
    phone: this.formBuilder.nonNullable.control(''),
    email: this.formBuilder.nonNullable.control(''),
  });

  constructor() {
    void this.load();
  }

  protected async save(): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');
    try {
      const profile = await this.companyDesktopService.save(this.form.getRawValue());
      this.form.setValue(profile);
      this.successMessage.set('Profil entreprise enregistre.');
    } catch (error) {
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  private async load(): Promise<void> {
    this.loading.set(true);
    this.errorMessage.set('');
    try {
      this.form.setValue(await this.companyDesktopService.get());
    } catch (error) {
      this.errorMessage.set(readTransportErrorMessage(error));
    } finally {
      this.loading.set(false);
    }
  }
}
