import React, { useRef } from "react";

interface RotaryKnobProps {
  label: string;
  value: number;
  min: number;
  max: number;
  defaultValue?: number;
  step?: number;
  color?: string;
  size?: number;
  formatValue?: (v: number) => string;
  onChange: (v: number) => void;
}

export const RotaryKnob: React.FC<RotaryKnobProps> = ({
  label,
  value,
  min,
  max,
  defaultValue = 0,
  step = 0.1,
  color = "#7C3AED",
  size = 34,
  formatValue,
  onChange,
}) => {
  const dragRef = useRef<{ startY: number; startVal: number } | null>(null);

  const norm = Math.max(0, Math.min(1, (value - min) / (max - min)));
  const startAngle = -135;
  const endAngle = 135;
  const angle = startAngle + norm * (endAngle - startAngle);

  const r = size * 0.4;
  const cx = size / 2;
  const cy = size / 2;

  const polarToCartesian = (deg: number) => {
    const rad = ((deg - 90) * Math.PI) / 180;
    return { x: cx + r * Math.cos(rad), y: cy + r * Math.sin(rad) };
  };

  const describeArc = (a1: number, a2: number) => {
    const p1 = polarToCartesian(a1);
    const p2 = polarToCartesian(a2);
    const largeArc = Math.abs(a2 - a1) > 180 ? 1 : 0;
    return `M ${p1.x} ${p1.y} A ${r} ${r} 0 ${largeArc} 1 ${p2.x} ${p2.y}`;
  };

  const handlePointerDown = (e: React.PointerEvent) => {
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    dragRef.current = { startY: e.clientY, startVal: value };
  };

  const handlePointerMove = (e: React.PointerEvent) => {
    if (!dragRef.current) return;
    const dy = dragRef.current.startY - e.clientY;
    const sensitivity = e.shiftKey ? 360 : 120;
    const delta = (dy / sensitivity) * (max - min);
    let next = Math.max(min, Math.min(max, dragRef.current.startVal + delta));
    next = Math.round(next / step) * step;
    if (Math.abs(next - value) >= step * 0.5) {
      onChange(Number(next.toFixed(2)));
    }
  };

  const handlePointerUp = (e: React.PointerEvent) => {
    if (dragRef.current) {
      dragRef.current = null;
      try {
        (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
      } catch {
        // ignore
      }
    }
  };

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const dir = e.deltaY < 0 ? 1 : -1;
    const mult = e.shiftKey ? 1 : 3;
    let next = Math.max(min, Math.min(max, value + dir * step * mult));
    next = Math.round(next / step) * step;
    onChange(Number(next.toFixed(2)));
  };

  const display = formatValue ? formatValue(value) : value.toFixed(1);

  return (
    <div
      className="flex flex-col items-center gap-0.5 cursor-ns-resize touch-none group"
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onDoubleClick={() => onChange(defaultValue)}
      onWheel={handleWheel}
      title={`${label}: ${display} (Arraste na vertical | Shift = fino | Duplo clique = resetar)`}
    >
      <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} className="drop-shadow">
        <path
          d={describeArc(startAngle, endAngle)}
          fill="none"
          stroke="#1e293b"
          strokeWidth={3}
          strokeLinecap="round"
        />
        {norm > 0.005 && (
          <path
            d={describeArc(startAngle, angle)}
            fill="none"
            stroke={color}
            strokeWidth={3}
            strokeLinecap="round"
            style={{ filter: `drop-shadow(0 0 3px ${color}88)` }}
          />
        )}
        <circle
          cx={cx}
          cy={cy}
          r={size * 0.28}
          fill="#151d2e"
          stroke="#475569"
          strokeWidth={1.2}
          className="group-hover:stroke-slate-300 transition-colors"
        />
        <line
          x1={cx}
          y1={cy}
          x2={cx + Math.cos(((angle - 90) * Math.PI) / 180) * (size * 0.22)}
          y2={cy + Math.sin(((angle - 90) * Math.PI) / 180) * (size * 0.22)}
          stroke="#f8fafc"
          strokeWidth={1.8}
          strokeLinecap="round"
        />
      </svg>
      <span className="text-[8.5px] font-bold tracking-wider uppercase text-slate-400">
        {label}
      </span>
      <span className="font-mono text-[9px] tabular-nums text-slate-300 leading-none">
        {display}
      </span>
    </div>
  );
};
