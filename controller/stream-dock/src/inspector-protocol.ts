/** Mensagens entre o plugin e o inspetor. O inspetor não fala com a API: o navegador mandaria `Origin`. */
export interface Option {
  id: string;
  name: string;
}

export interface TargetOption extends Option {
  isMicrophone: boolean;
}

export interface OptionsRequest {
  event: "getOptions";
}

export interface OptionsMessage {
  event: "options";
  /** Aviso a mostrar no topo, como o de app fechado. */
  notice: string;
  targets: TargetOption[];
  /** Os canais, sem o geral. */
  channels: Option[];
  presets: Option[];
  outputs: Option[];
  inputs: Option[];
}
