import { SYSTEM_SOUNDS, type AudioApplication, type MixerState } from '../../shared/contract';

export interface ChannelApplication extends AudioApplication {
  /** Tem canal escolhido pelo usuário, em vez de seguir o padrão. */
  hasOwnRoute: boolean;
}

/** Programas de cada canal. Os que têm rota e estão fechados aparecem como inativos. */
export function groupApplications(
  applications: AudioApplication[],
  { routes, defaultChannel, channels }: MixerState,
): Map<string, ChannelApplication[]> {
  const groups = new Map<string, ChannelApplication[]>(channels.map(({ id }) => [id, []]));
  const running = new Set(applications.map(({ executable }) => executable));
  const closed = Object.keys(routes)
    .filter((executable) => !running.has(executable))
    .map((executable) => ({ executable, displayName: nameFromExecutable(executable), active: false }));

  for (const application of [...applications, ...closed]) {
    const route = routes[application.executable];
    groups
      .get(route ?? defaultChannel)
      ?.push({ ...application, hasOwnRoute: route !== undefined });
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
  const name = executable.replace(/\.exe$/, '');
  return name.charAt(0).toUpperCase() + name.slice(1);
}
