export interface NavigationLink {
  readonly label: string;
  readonly route: string;
}

export interface NavigationGroup {
  readonly label: string;
  readonly route?: string;
  readonly links: readonly NavigationLink[];
}
