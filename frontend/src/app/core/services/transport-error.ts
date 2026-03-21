export interface TransportError {
  code: string;
  message: string;
  status: number;
  timestamp: string;
}

export function createTransportError(
  code: string,
  message: string,
  status: number,
): TransportError {
  return {
    code,
    message,
    status,
    timestamp: new Date().toISOString(),
  };
}

export function createDesktopBackendUnavailableError(feature: string): TransportError {
  return createTransportError(
    'DESKTOP_BACKEND_UNAVAILABLE',
    `Le backend desktop Tauri est indisponible pour ${feature}. Lancez l'application desktop pour utiliser cette fonctionnalite.`,
    503,
  );
}

export function readTransportErrorMessage(
  error: unknown,
  fallback = 'Une erreur technique est survenue.',
): string {
  if (isTransportError(error)) {
    return error.message;
  }

  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }

  return fallback;
}

function isTransportError(error: unknown): error is TransportError {
  if (!error || typeof error !== 'object') {
    return false;
  }

  const candidate = error as Partial<TransportError>;
  return (
    typeof candidate.code === 'string' &&
    typeof candidate.message === 'string' &&
    typeof candidate.status === 'number' &&
    typeof candidate.timestamp === 'string'
  );
}
