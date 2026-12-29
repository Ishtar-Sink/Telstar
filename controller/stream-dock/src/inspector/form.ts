import { defaultMix } from "../actions/level-target";
import { executableName, readApplicationTarget } from "../mixer/applications";
import type { Option, OptionsMessage } from "../inspector-protocol";
import type { MixSelection } from "../mixer/types";
import { DEFAULT_SETTINGS, readTextList, type ActionName, type RawSettings } from "../settings";

type Field = HTMLSelectElement | HTMLInputElement;
type OptionSource = Exclude<keyof OptionsMessage, "event" | "notice">;

const UNAVAILABLE = "Escolha salva (indisponível)";

/** Um programa fechado e sem ajustes próprios não vem na lista do app. */
function unavailableName(target: string): string {
  const executable = readApplicationTarget(target);
  return executable === undefined ? UNAVAILABLE : `${executableName(executable)} (fechado)`;
}

/** Formulário do inspetor: liga os campos marcados com `data-setting` às configurações da ação. */
export class SettingsForm {
  private readonly form: HTMLFormElement;
  private readonly fields: Field[];
  /** Grupos em que dá para marcar várias opções; a configuração guarda a lista. */
  private readonly choices: HTMLElement[];
  private lists: Partial<Record<OptionSource, Option[]>> = {};
  private readonly defaults: RawSettings;
  private settings: RawSettings = {};
  private microphones = new Set<string>();

  constructor(
    private readonly document: Document,
    private readonly save: (settings: RawSettings) => void,
  ) {
    this.form = document.querySelector("form")!;
    this.fields = [...this.form.querySelectorAll<Field>("[data-setting]")];
    this.choices = [...this.form.querySelectorAll<HTMLElement>("[data-choices]")];
    this.defaults = DEFAULT_SETTINGS[this.form.dataset.action as ActionName];
    this.form.addEventListener("change", (event) => {
      const field = event.target as Field;
      const group = field.closest<HTMLElement>("[data-choices]");
      if (group) this.handleChoice(group);
      else this.handleChange(field);
    });
    this.form.addEventListener("submit", (event) => event.preventDefault());
  }

  showSettings(settings: RawSettings): void {
    this.settings = settings;
    for (const field of this.fields) this.fill(field);
    for (const group of this.choices) this.fillChoices(group);
    this.updateVisibility();
  }

  showOptions(message: OptionsMessage): void {
    const notice = this.document.getElementById("notice")!;
    notice.textContent = message.notice;
    notice.hidden = message.notice === "";
    this.microphones = new Set(message.targets.filter((it) => it.isMicrophone).map(({ id }) => id));
    this.lists = message;
    for (const group of this.choices) this.fillChoices(group);
    for (const field of this.fields) {
      const source = field.dataset.options as OptionSource | undefined;
      if (!source) continue;
      const placeholder = source !== "targets" ? [{ id: "", name: "Escolha…" }] : [];
      field.replaceChildren(...[...placeholder, ...message[source]].map((it) => this.option(it)));
      if (source === "targets" && message.applications.length > 0) {
        field.append(this.optionGroup("Programas", message.applications));
      }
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

  private handleChoice(group: HTMLElement): void {
    const marked = [...group.querySelectorAll<HTMLInputElement>("input:checked")];
    const chosen = marked.map(({ value }) => value);
    this.settings = { ...this.settings, [group.dataset.choices!]: chosen };
    this.save(this.settings);
  }

  private fillChoices(group: HTMLElement): void {
    const options = this.lists[group.dataset.options as OptionSource] ?? [];
    const chosen = readTextList(this.settings[group.dataset.choices!]);
    const missing = chosen.filter((id) => !options.some((it) => it.id === id));
    const all = [...options, ...missing.map((id) => ({ id, name: UNAVAILABLE }))];
    group.replaceChildren(...all.map((it) => this.choice(it, chosen.includes(it.id))));
  }

  private choice({ id, name }: Option, checked: boolean): HTMLLabelElement {
    const label = this.document.createElement("label");
    const input = this.document.createElement("input");
    input.type = "checkbox";
    input.value = id;
    input.checked = checked;
    label.append(input, name);
    return label;
  }

  private fill(field: Field): void {
    const value = this.valueOf(field.dataset.setting!);
    const missing =
      field.dataset.options && ![...(field as HTMLSelectElement).options].some((it) => it.value === value);
    // A escolha salva continua visível mesmo fora da lista, para não parecer que virou outra.
    if (missing) field.append(this.option({ id: value, name: unavailableName(value) }));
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
    const isApplication = readApplicationTarget(this.valueOf("target")) !== undefined;
    for (const element of this.form.querySelectorAll<HTMLElement>("[data-channel-only]")) {
      element.hidden = isApplication;
    }
  }

  private optionGroup(label: string, options: Option[]): HTMLOptGroupElement {
    const group = this.document.createElement("optgroup");
    group.label = label;
    group.append(...options.map((it) => this.option(it)));
    return group;
  }

  private option({ id, name }: Option): HTMLOptionElement {
    const option = this.document.createElement("option");
    option.value = id;
    option.textContent = name;
    return option;
  }
}
