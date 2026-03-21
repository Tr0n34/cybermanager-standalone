import { Component, inject, signal } from '@angular/core';
import { ActivatedRoute, Router } from '@angular/router';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { readTransportErrorMessage } from '../../../../core/services/transport-error';
import { AuthDesktopService } from '../../services/auth-desktop.service';
import { AuthSession } from '../../models/auth-session';

@Component({
  selector: 'app-auth-page',
  imports: [ReactiveFormsModule],
  templateUrl: './auth-page.component.html',
  styleUrl: './auth-page.component.css',
})
export class AuthPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly authDesktopService = inject(AuthDesktopService);
  private readonly router = inject(Router);
  private readonly route = inject(ActivatedRoute);

  protected readonly session = signal<AuthSession | null>(null);
  protected readonly loading = signal(true);
  protected readonly errorMessage = signal('');

  protected readonly loginForm = this.formBuilder.group({
    username: this.formBuilder.nonNullable.control(''),
    password: this.formBuilder.nonNullable.control(''),
  });

  constructor() {
    void this.load();
  }

  protected async submit(): Promise<void> {
    this.errorMessage.set('');
    try {
      const session = await this.authDesktopService.login(this.loginForm.getRawValue());
      this.session.set(session);
      if (session.authenticated) {
        await this.navigateAfterLogin();
      }
    } catch (error) {
      this.errorMessage.set(readTransportErrorMessage(error, "La connexion n'a pas abouti."));
    }
  }

  private async load(): Promise<void> {
    this.loading.set(true);
    try {
      const session = await this.authDesktopService.getState();
      this.session.set(session);
      if (session.authenticated) {
        await this.navigateAfterLogin();
      }
    } catch (error) {
      this.session.set(null);
      this.errorMessage.set(readTransportErrorMessage(error));
    } finally {
      this.loading.set(false);
    }
  }

  private async navigateAfterLogin(): Promise<void> {
    const redirectTo = this.route.snapshot.queryParamMap.get('redirectTo')?.trim();
    await this.router.navigateByUrl(redirectTo || '/sessions');
  }
}
