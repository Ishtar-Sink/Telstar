import {
  FULL_LEVEL,
  CALLS,
  SYSTEM_SOUNDS,
  type AudioApplication,
  type Level,
  type MixerState,
} from '../../shared/contract';

export interface ChannelApplication extends AudioApplication {
  /** Fechado, só aparece por ter uma rota. */
  isOpen: boolean;
  /** Tem canal escolhido pelo usuário, em vez de seguir o padrão. */
  hasOwnRoute: boolean;
  level: Level;
  /** Nome que o programa informa, sem o apelido dado pelo usuário. */
  originalName: string;
}

/** Programas de cada canal. Os que têm rota e estão fechados aparecem como inativos. */
export function groupApplications(
  applications: AudioApplication[],
  { routes, applicationNames, applicationLevels, defaultChannel, channels }: MixerState,
): Map<string, ChannelApplication[]> {
  const groups = new Map<string, ChannelApplication[]>(channels.map(({ id }) => [id, []]));
  const running = new Set(applications.map(({ executable }) => executable));
  const closed = Object.keys(routes)
    .filter((executable) => !running.has(executable))
    .map((executable) => ({ executable, displayName: nameFromExecutable(executable), active: false }));

  for (const application of [...applications, ...closed]) {
    const { executable, displayName: originalName } = application;
    const route = routes[executable];
    const displayName = applicationNames[executable] ?? originalName;
    groups
      .get(route ?? defaultChannel)
      ?.push({
        ...application,
        displayName,
        originalName,
        level: applicationLevels[executable] ?? FULL_LEVEL,
        isOpen: running.has(executable),
        hasOwnRoute: route !== undefined,
      });
  }
  for (const group of groups.values()) {
    group.sort(
      (a, b) => Number(b.active) - Number(a.active) || a.displayName.localeCompare(b.displayName),
    );
  }
  return groups;
}

function nameFromExecutable(executable: string): string {
  if (executable === SYSTEM_SOUNDS) return 'Sons do sistema';
  if (executable === CALLS) return 'Chamadas';
  const name = executable.replace(/\.exe$/, '');
  return name.charAt(0).toUpperCase() + name.slice(1);
}
