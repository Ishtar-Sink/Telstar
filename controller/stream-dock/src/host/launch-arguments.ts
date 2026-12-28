export interface LaunchArguments {
  port: string;
  pluginUuid: string;
  registerEvent: string;
}

/** Lê os pares `-port`, `-pluginUUID` e `-registerEvent` com que o host abre o plugin. */
export function parseLaunchArguments(argv: string[]): LaunchArguments {
  const read = (name: string): string => {
    const index = argv.indexOf(name);
    const value = index < 0 ? undefined : argv[index + 1];
    if (value === undefined) throw new Error(`Argumento ausente: ${name}`);
    return value;
  };
  return {
    port: read("-port"),
    pluginUuid: read("-pluginUUID"),
    registerEvent: read("-registerEvent"),
  };
}
