import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { TransportError, UserRecord } from '../../models/user-record';
import { UsersDesktopService } from '../../services/users-desktop.service';

type UserModalMode = 'create' | 'edit' | null;

@Component({
  selector: 'app-users-page',
  imports: [ReactiveFormsModule],
  templateUrl: './users-page.component.html',
  styleUrl: './users-page.component.css',
})
export class UsersPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly usersDesktopService = inject(UsersDesktopService);

  protected readonly loading = signal(true);
  protected readonly saving = signal(false);
  protected readonly filtersOpen = signal(false);
  protected readonly modalMode = signal<UserModalMode>(null);
  protected readonly selectedUserId = signal<number | null>(null);
  protected readonly users = signal<readonly UserRecord[]>([]);
  protected readonly currentPage = signal(1);
  protected readonly errorMessage = signal('');
  protected readonly successMessage = signal('');

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
    status: this.formBuilder.nonNullable.control('' as '' | 'ACTIVE' | 'DISABLED'),
    pageSize: this.formBuilder.nonNullable.control(10),
  });

  protected readonly editorForm = this.formBuilder.group({
    id: this.formBuilder.control<number | null>(null),
    fullName: this.formBuilder.nonNullable.control(''),
    email: this.formBuilder.nonNullable.control(''),
    administrator: this.formBuilder.nonNullable.control(false),
    employee: this.formBuilder.nonNullable.control(true),
  });

  constructor() {
    void this.loadUsers();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected onFiltersChanged(): void {
    this.currentPage.set(1);
    void this.loadUsers();
  }

  protected openCreateModal(): void {
    this.errorMessage.set('');
    this.successMessage.set('');
    this.selectedUserId.set(null);
    this.modalMode.set('create');
    this.editorForm.setValue({
      id: null,
      fullName: '',
      email: '',
      administrator: false,
      employee: true,
    });
  }

  protected async openEdition(userId: number): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      const user = await this.usersDesktopService.getDetails(userId);
      this.selectedUserId.set(user.id);
      this.modalMode.set('edit');
      this.editorForm.setValue({
        id: user.id,
        fullName: user.fullName,
        email: user.email,
        administrator: user.roles.includes('ADMINISTRATOR'),
        employee: user.roles.includes('EMPLOYEE'),
      });
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected closeModal(): void {
    this.modalMode.set(null);
    this.selectedUserId.set(null);
    this.errorMessage.set('');
  }

  protected async submit(): Promise<void> {
    const value = this.editorForm.getRawValue();
    const roles = [
      value.administrator ? 'ADMINISTRATOR' : null,
      value.employee ? 'EMPLOYEE' : null,
    ].filter((entry): entry is string => entry !== null);

    this.saving.set(true);
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      if (value.id) {
        await this.usersDesktopService.update({
          id: value.id,
          fullName: value.fullName,
          email: value.email,
          roles,
        });
        this.successMessage.set('Utilisateur mis a jour.');
      } else {
        await this.usersDesktopService.create({
          fullName: value.fullName,
          email: value.email,
          roles,
        });
        this.successMessage.set('Utilisateur cree.');
        this.revealCreatedUser();
      }

      await this.loadUsers();
      this.closeModal();
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      this.saving.set(false);
    }
  }

  protected async toggleUserStatus(user: UserRecord): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      if (user.status === 'ACTIVE') {
        await this.usersDesktopService.disable(user.id);
      } else {
        await this.usersDesktopService.enable(user.id);
      }

      this.successMessage.set(
        user.status === 'ACTIVE' ? 'Utilisateur desactive.' : 'Utilisateur reactive.',
      );
      await this.loadUsers();
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected async deleteSelectedUser(): Promise<void> {
    const id = this.editorForm.getRawValue().id;
    if (!id) {
      return;
    }

    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      await this.usersDesktopService.delete(id);
      this.successMessage.set('Utilisateur supprime.');
      await this.loadUsers();
      this.closeModal();
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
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

  protected visibleUsers(): readonly UserRecord[] {
    const start = (this.currentPage() - 1) * this.pageSize();
    return this.users().slice(start, start + this.pageSize());
  }

  protected totalPages(): number {
    return Math.max(1, Math.ceil(this.users().length / this.pageSize()));
  }

  protected hasMultiplePages(): boolean {
    return this.totalPages() > 1;
  }

  protected roleLabel(role: string): string {
    return role === 'ADMINISTRATOR' ? 'Administrateur' : 'Employe';
  }

  private async loadUsers(): Promise<void> {
    this.loading.set(true);

    try {
      const value = this.filtersForm.getRawValue();
      const users = await this.usersDesktopService.search({
        term: value.term,
        status: value.status,
      });
      this.users.set(users);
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

  private revealCreatedUser(): void {
    this.currentPage.set(1);
    this.filtersForm.patchValue({
      term: '',
      status: '',
    });
  }
}
