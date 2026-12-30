/**
 * Sistema para o qual a interface foi compilada. No Linux o motor cria os dispositivos virtuais, e
 * faltam o surround e o filtro da NVIDIA.
 */
export const IS_LINUX: boolean = import.meta.env.VITE_PLATFORM === 'linux';
