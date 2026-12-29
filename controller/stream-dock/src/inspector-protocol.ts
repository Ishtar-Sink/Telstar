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
  /** Alvos que são programas, para as mesmas ações de volume. */
  applications: Option[];
  /** Os canais, sem o geral. */
  channels: Option[];
  /** Os canais que recebem programas. */
  applicationChannels: Option[];
  presets: Option[];
  outputs: Option[];
  inputs: Option[];
}
