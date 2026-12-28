import { defaultMix } from "../actions/level-target";
import type { Option, OptionsMessage } from "../inspector-protocol";
import type { MixSelection } from "../mixer/types";
import { DEFAULT_SETTINGS, type ActionName, type RawSettings } from "../settings";

type Field = HTMLSelectElement | HTMLInputElement;

/** Formulário do inspetor: liga os campos marcados com `data-setting` às configurações da ação. */
export class SettingsForm {
  private readonly form: HTMLFormElement;
  private readonly fields: Field[];
  private readonly defaults: RawSettings;
  private settings: RawSettings = {};
  private microphones = new Set<string>();

  constructor(
    private readonly document: Document,
    private readonly save: (settings: RawSettings) => void,
  ) {
    this.form = document.querySelector("form")!;
    this.fields = [...this.form.querySelectorAll<Field>("[data-setting]")];
    this.defaults = DEFAULT_SETTINGS[this.form.dataset.action as ActionName];
    this.form.addEventListener("change", (event) => this.handleChange(event.target as Field));
    this.form.addEventListener("submit", (event) => event.preventDefault());
  }

  showSettings(settings: RawSettings): void {
    this.settings = settings;
    for (const field of this.fields) this.fill(field);
    this.updateVisibility();
  }

  showOptions(message: OptionsMessage): void {
    const notice = this.document.getElementById("notice")!;
    notice.textContent = message.notice;
    notice.hidden = message.notice === "";
    this.microphones = new Set(message.targets.filter((it) => it.isMicrophone).map(({ id }) => id));
    for (const field of this.fields) {
      const source = field.dataset.options as "targets" | "outputs" | "inputs" | undefined;
      if (!source) continue;
      const placeholder = source !== "targets" ? [{ id: "", name: "Escolha…" }] : [];
      field.replaceChildren(...[...placeholder, ...message[source]].map((it) => this.option(it)));
      this.fill(field);
    }
    this.refillMix();
  }

  private handleChange(field: Field): void {
    if (!field.checkValidity() || (field.type === "number" && field.value === "")) return;
    const value = field.type === "number" ? Number(field.value) : field.value;
    this.settings = { ...this.settings, [field.dataset.setting!]: value };
    this.updateVisibility();
    this.refillMix();
    this.save(this.settings);
  }

  private fill(field: Field): void {
    const value = this.valueOf(field.dataset.setting!);
    const missing =
      field.dataset.options && ![...(field as HTMLSelectElement).options].some((it) => it.value === value);
    // A escolha salva continua visível mesmo fora da lista, para não parecer que virou outra.
    if (missing) field.append(this.option({ id: value, name: "Escolha salva (indisponível)" }));
    field.value = value;
  }

  /** A mixagem de fábrica depende do canal: trocar um pode mudar a outra. */
  private refillMix(): void {
    const field = this.fields.find((it) => it.dataset.setting === "mix");
    if (field) this.fill(field);
  }

  private valueOf(name: string): string {
    return String(this.settings[name] ?? this.defaultOf(name) ?? "");
  }

  private defaultOf(name: string): unknown {
    if (name !== "mix") return this.defaults[name];
    return defaultMix(this.defaults.mix as MixSelection, this.microphones.has(this.valueOf("target")));
  }

  private updateVisibility(): void {
    for (const element of this.form.querySelectorAll<HTMLElement>("[data-visible-when]")) {
      const [name = "", expected] = element.dataset.visibleWhen!.split("=");
      element.hidden = this.valueOf(name) !== expected;
    }
  }

  private option({ id, name }: Option): HTMLOptionElement {
    const option = this.document.createElement("option");
    option.value = id;
    option.textContent = name;
    return option;
  }
}
