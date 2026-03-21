import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { TransportError, WorkstationRecord } from '../../models/workstation-record';
import { WorkstationsDesktopService } from '../../services/workstations-desktop.service';

@Component({
  selector: 'app-workstations-page',
  imports: [ReactiveFormsModule],
  templateUrl: './workstations-page.component.html',
  styleUrl: './workstations-page.component.css',
})
export class WorkstationsPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly workstationsDesktopService = inject(WorkstationsDesktopService);

  protected readonly loading = signal(true);
  protected readonly saving = signal(false);
  protected readonly filtersOpen = signal(false);
  protected readonly createModalOpen = signal(false);
  protected readonly editModalOpen = signal(false);
  protected readonly selectedWorkstationId = signal<number | null>(null);
  protected readonly workstations = signal<readonly WorkstationRecord[]>([]);
  protected readonly currentPage = signal(1);
  protected readonly errorMessage = signal('');
  protected readonly successMessage = signal('');

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
    pageSize: this.formBuilder.nonNullable.control(10),
  });

  protected readonly editorForm = this.formBuilder.group({
    id: this.formBuilder.control<number | null>(null),
    name: this.formBuilder.nonNullable.control(''),
  });

  constructor() {
    void this.loadWorkstations();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected onFiltersChanged(): void {
    this.currentPage.set(1);
    void this.loadWorkstations();
  }

  protected openCreateModal(): void {
    this.errorMessage.set('');
    this.successMessage.set('');
    this.selectedWorkstationId.set(null);
    this.editModalOpen.set(false);
    this.createModalOpen.set(true);
    this.editorForm.setValue({ id: null, name: '' });
  }

  protected async openEdition(workstationId: number): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      const workstation = await this.workstationsDesktopService.getDetails(workstationId);
      this.selectedWorkstationId.set(workstation.id);
      this.createModalOpen.set(false);
      this.editModalOpen.set(true);
      this.editorForm.setValue({
        id: workstation.id,
        name: workstation.name,
      });
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected closeCreateModal(): void {
    this.createModalOpen.set(false);
    this.selectedWorkstationId.set(null);
    this.errorMessage.set('');
  }

  protected closeEditModal(): void {
    this.editModalOpen.set(false);
    this.selectedWorkstationId.set(null);
    this.errorMessage.set('');
  }

  protected async submit(): Promise<void> {
    const value = this.editorForm.getRawValue();

    this.saving.set(true);
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      if (value.id) {
        await this.workstationsDesktopService.update({
          id: value.id,
          name: value.name,
        });
        this.successMessage.set('Poste mis a jour.');
      } else {
        await this.workstationsDesktopService.create({
          name: value.name,
        });
        this.successMessage.set('Poste cree.');
        this.revealCreatedWorkstation();
      }

      await this.loadWorkstations();
      if (value.id) {
        this.closeEditModal();
      } else {
        this.closeCreateModal();
      }
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      this.saving.set(false);
    }
  }

  protected previousPage(): void {
    if (this.currentPage() > 1) {
      this.currentPage.update((value) => value - 1);
    }
  }

  protected nextPage(): void {
    if (this.currentPage() < this.totalPages()) {
      this.currentPage.update((value) => value + 1);
    }
  }

  protected visibleWorkstations(): readonly WorkstationRecord[] {
    const start = (this.currentPage() - 1) * this.pageSize();
    return this.workstations().slice(start, start + this.pageSize());
  }

  protected totalPages(): number {
    return Math.max(1, Math.ceil(this.workstations().length / this.pageSize()));
  }

  protected hasMultiplePages(): boolean {
    return this.totalPages() > 1;
  }

  private async loadWorkstations(): Promise<void> {
    this.loading.set(true);

    try {
      const value = this.filtersForm.getRawValue();
      const workstations = await this.workstationsDesktopService.search({
        term: value.term,
      });
      this.workstations.set(workstations);
      this.currentPage.set(Math.min(this.currentPage(), Math.max(1, this.totalPages())));
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      this.loading.set(false);
    }
  }

  private readErrorMessage(error: unknown): string {
    if (typeof error === 'object' && error && 'message' in error) {
      return (error as TransportError).message;
    }

    return 'Une erreur technique est survenue.';
  }

  private pageSize(): number {
    return Number(this.filtersForm.getRawValue().pageSize || 10);
  }

  private revealCreatedWorkstation(): void {
    this.currentPage.set(1);
    this.filtersForm.patchValue({ term: '' });
  }
}
