import { describe, expect, it } from "vitest";
import { SseParser } from "../src/mixer/sse-parser";

describe("SseParser", () => {
  const text = ': ping\r\nevent: state\r\ndata: {"a":\r\ndata: 1}\r\n\r\ndata: solto\r\n\r\n';
  const expected = [
    { event: "state", data: '{"a":\n1}' },
    { event: "message", data: "solto" },
  ];

  it.each([1, 2, 3, 7, text.length])("junta eventos em pedaços de %i caracteres", (size) => {
    const parser = new SseParser();
    const events = [];
    for (let i = 0; i < text.length; i += size) events.push(...parser.push(text.slice(i, i + size)));
    expect(events).toEqual(expected);
  });

  it("aceita quebras só com \\n e ignora comentários de keep-alive", () => {
    const parser = new SseParser();
    expect(parser.push(":\n\n")).toEqual([]);
    expect(parser.push("event:state\ndata:x\n\n")).toEqual([{ event: "state", data: "x" }]);
  });
});
