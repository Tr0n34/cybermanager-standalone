import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { PricingRuleRecord } from '../../models/sales-record';
import { SalesDesktopService } from '../../services/sales-desktop.service';

@Component({
  selector: 'app-sales-page',
  imports: [ReactiveFormsModule],
  templateUrl: './sales-page.component.html',
  styleUrl: './sales-page.component.css',
})
export class SalesPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly salesDesktopService = inject(SalesDesktopService);

  protected readonly createModalOpen = signal(false);
  protected readonly pricing = signal<readonly PricingRuleRecord[]>([]);
  protected readonly draftRules = signal<readonly PricingRuleRecord[]>([]);
  protected readonly message = signal('');
  protected readonly errorMessage = signal('');

  protected readonly createRuleForm = this.formBuilder.group({
    durationMinutes: this.formBuilder.control<number | null>(null),
    priceCents: this.formBuilder.control<number | null>(null),
    vatRatePercent: this.formBuilder.nonNullable.control(20),
  });

  constructor() {
    void this.load();
  }

  protected openCreateModal(): void {
    this.errorMessage.set('');
    this.message.set('');
    this.createModalOpen.set(true);
    this.createRuleForm.setValue({
      durationMinutes: null,
      priceCents: null,
      vatRatePercent: 20,
    });
  }

  protected closeCreateModal(): void {
    this.createModalOpen.set(false);
    this.errorMessage.set('');
  }

  protected async load(): Promise<void> {
    const pricing = await this.salesDesktopService.getPricing();
    this.pricing.set(pricing);
    this.draftRules.set(pricing.map((rule) => structuredClone(rule)));
  }

  protected addRule(): void {
    const value = this.createRuleForm.getRawValue();
    if (
      !value.durationMinutes ||
      value.durationMinutes <= 0 ||
      !value.priceCents ||
      value.priceCents <= 0 ||
      value.vatRatePercent < 0 ||
      value.vatRatePercent > 100
    ) {
      this.errorMessage.set('Renseignez une duree, un prix et une TVA valides.');
      return;
    }
    const durationMinutes = value.durationMinutes;
    const priceCents = value.priceCents;
    const vatRatePercent = value.vatRatePercent;
    const nextId = Math.max(0, ...this.draftRules().map((rule) => rule.id)) + 1;
    this.draftRules.update((rules) => [
      ...rules,
      {
        id: nextId,
        hours: Math.floor(durationMinutes / 60),
        minutes: durationMinutes % 60,
        durationMinutes,
        priceCents,
        vatRatePercent,
      },
    ]);
    this.message.set("Ligne ajoutee localement. La grille ne sera enregistree qu'apres clic sur Enregistrer.");
    this.errorMessage.set('');
    this.closeCreateModal();
  }

  protected removeRule(ruleId: number): void {
    this.draftRules.update((rules) => rules.filter((rule) => rule.id !== ruleId));
    this.message.set("Grille modifiee localement. Pensez a cliquer sur Enregistrer pour valider.");
  }

  protected updateDuration(ruleId: number, durationMinutes: number): void {
    this.draftRules.update((rules) =>
      rules.map((rule) =>
        rule.id !== ruleId
          ? rule
          : {
              ...rule,
              durationMinutes,
              hours: Math.floor(durationMinutes / 60),
              minutes: durationMinutes % 60,
            },
      ),
    );
  }

  protected updatePrice(ruleId: number, priceCents: number): void {
    this.draftRules.update((rules) =>
      rules.map((rule) => (rule.id !== ruleId ? rule : { ...rule, priceCents })),
    );
  }

  protected updateVatRate(ruleId: number, vatRatePercent: number): void {
    this.draftRules.update((rules) =>
      rules.map((rule) => (rule.id !== ruleId ? rule : { ...rule, vatRatePercent })),
    );
  }

  protected async savePricing(): Promise<void> {
    const saved = await this.salesDesktopService.replacePricing(
      this.draftRules()
        .filter((rule) => rule.durationMinutes > 0 && rule.priceCents > 0)
        .sort((left, right) => left.durationMinutes - right.durationMinutes),
    );
    this.pricing.set(saved);
    this.draftRules.set(saved.map((rule) => structuredClone(rule)));
    this.message.set('Grille tarifaire enregistree.');
  }

  protected money(value: number): string {
    return `${(value / 100).toFixed(2)} EUR`;
  }
}
