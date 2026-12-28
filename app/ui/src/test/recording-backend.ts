import { createDemoBackend, type DemoScenario } from '../demo/demo-backend';
import type { MixerBackend } from '../shared/backend';
import type { Command } from '../shared/contract';

/** Demonstração sem espera que anota os comandos recebidos. */
export function createRecordingBackend(scenario?: DemoScenario) {
  const demo = createDemoBackend({ scenario, latencyMs: 0 });
  const commands: Command[] = [];
  const backend: MixerBackend = {
    ...demo,
    execute(command) {
      commands.push(command);
      return demo.execute(command);
    },
  };
  return { backend, commands };
}
