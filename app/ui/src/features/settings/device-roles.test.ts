import { NO_DEVICES, createDemoState } from '../../demo/demo-data';
import type { AudioDevice } from '../../shared/contract';
import { readDeviceRoles, suggestCables } from './device-roles';

const cable = (name: string): AudioDevice => ({
  id: name,
  name: `${name} Input`,
  direction: 'output',
  headphones: false,
  channels: 2,
});
const MAIN = cable('CABLE');
const [A, B, HIFI] = [cable('CABLE-A'), cable('CABLE-B'), cable('Hi-Fi Cable')];

function suggest(streamerMode: boolean, devices: AudioDevice[]) {
  const state = { ...createDemoState(), streamerMode, devices: NO_DEVICES };
  const { roles, chosen } = readDeviceRoles(state);
  const suggestions = suggestCables(devices, chosen, roles);
  return Object.fromEntries(suggestions.map(({ role, device }) => [role, device]));
}

describe('cabos sugeridos', () => {
  it.each([
    [true, [MAIN, A, B], { sink: MAIN.id, stream: A.id, virtualMicrophone: B.id }],
    [true, [MAIN, A, HIFI], { sink: MAIN.id, stream: A.id, virtualMicrophone: HIFI.id }],
    [true, [MAIN, HIFI], { sink: MAIN.id, stream: HIFI.id }],
    [false, [MAIN, HIFI], { sink: MAIN.id, virtualMicrophone: HIFI.id }],
    [false, [MAIN, A, B], { sink: MAIN.id, virtualMicrophone: B.id }],
  ])('modo streamer %s, com %j', (streamerMode, devices, expected) => {
    expect(suggest(streamerMode, devices)).toEqual(expected);
  });
});
