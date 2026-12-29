import { afterEach, describe, expect, it, vi } from "vitest";
import React from "react";

// The frontend test suite runs in Node without a DOM implementation.
// Exercise the actual component with an open state and capture its portal.
vi.mock("react", async (importOriginal) => {
  const actual = await importOriginal<typeof import("react")>();
  return {
    ...actual,
    useState: (initial: unknown) => [initial === false ? true : initial, vi.fn()],
    useRef: (initial: unknown) => ({ current: initial }),
    useId: () => "test-select",
    useMemo: (factory: () => unknown) => factory(),
    useCallback: (callback: unknown) => callback,
    useEffect: () => {},
    useLayoutEffect: () => {},
  };
});

vi.mock("react-dom", async (importOriginal) => {
  const actual = await importOriginal<typeof import("react-dom")>();
  return {
    ...actual,
    createPortal: vi.fn((children: React.ReactNode, container: unknown) => ({
      portal: true,
      children,
      container,
    })),
  };
});

import { createPortal } from "react-dom";
import { FluentSelect } from "../components/FluentSelect";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

describe("FluentSelect dropdown portal", () => {
  it("renders the open listbox directly into document.body above other cards", () => {
    const body = { name: "body" };
    const onChange = vi.fn();
    vi.stubGlobal("document", { body });

    const tree = (FluentSelect as (props: React.ComponentProps<typeof FluentSelect>) => React.ReactElement<{ children: React.ReactNode[] }>)({
      value: "asia-shanghai",
      ariaLabel: "时区",
      options: [
        { value: "asia-shanghai", label: "上海" },
        { value: "utc", label: "UTC" },
      ],
      onChange,
    });

    expect(createPortal).toHaveBeenCalledTimes(1);
    const [menu, container] = vi.mocked(createPortal).mock.calls[0] as [
      React.ReactElement<{
        role: string;
        className: string;
        style: React.CSSProperties;
        children: React.ReactElement<{ children: React.ReactElement<{ onClick: () => void }> }>[];
      }>,
      unknown,
    ];
    expect(container).toBe(body);
    expect(menu.props.role).toBe("listbox");
    expect(menu.props.className).toBe("fluent-select-menu");
    expect(menu.props.style.position).toBe("fixed");
    expect(menu.props.style.zIndex).toBeGreaterThanOrEqual(10000);
    expect(tree.props.children.some(
      (child) => React.isValidElement(child) && (child.props as { role?: string }).role === "listbox",
    )).toBe(false);

    menu.props.children[1].props.children.props.onClick();
    expect(onChange).toHaveBeenCalledWith("utc");
  });
});
