import { useEffect, useRef, useState } from "react";
import type { ReactElement } from "react";
import Icon from "../icon.tsx";

const WEEKDAYS = ["日", "一", "二", "三", "四", "五", "六"] as const;

export interface ParsedIsoDate {
  year: number;
  monthIndex: number;
  day: number;
}

export interface CalendarCell {
  day: number;
  iso: string;
}

export interface DatePickerProps {
  id?: string;
  value?: string;
  min?: string;
  max?: string;
  onChange: (value: string) => void;
  placeholder?: string;
}

export function formatIsoDate(year: number, monthIndex: number, day: number): string {
  return `${String(year).padStart(4, "0")}-${String(monthIndex + 1).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

export function parseIsoDate(value: unknown): ParsedIsoDate | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(String(value || "").trim());
  if (!match) return null;
  const year = Number(match[1]);
  const monthIndex = Number(match[2]) - 1;
  const day = Number(match[3]);
  const date = new Date(year, monthIndex, day);
  if (date.getFullYear() !== year || date.getMonth() !== monthIndex || date.getDate() !== day) {
    return null;
  }
  return { year, monthIndex, day };
}

export function isDateDisabled(iso: string, min?: string, max?: string): boolean {
  if (!iso) return false;
  if (min && iso < min) return true;
  if (max && iso > max) return true;
  return false;
}

export function buildCalendarCells(year: number, monthIndex: number): Array<CalendarCell | null> {
  const firstDay = new Date(year, monthIndex, 1).getDay();
  const daysInMonth = new Date(year, monthIndex + 1, 0).getDate();
  const cells: Array<CalendarCell | null> = [];
  for (let i = 0; i < firstDay; i += 1) {
    cells.push(null);
  }
  for (let day = 1; day <= daysInMonth; day += 1) {
    cells.push({ day, iso: formatIsoDate(year, monthIndex, day) });
  }
  return cells;
}

export function DatePicker({
  id,
  value = "",
  min,
  max,
  onChange,
  placeholder = "YYYY-MM-DD",
}: DatePickerProps): ReactElement {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const parsed = parseIsoDate(value);
  const now = new Date();
  const [open, setOpen] = useState(false);
  const [viewYear, setViewYear] = useState(parsed?.year ?? now.getFullYear());
  const [viewMonth, setViewMonth] = useState(parsed?.monthIndex ?? now.getMonth());

  useEffect(() => {
    if (parsed) {
      setViewYear(parsed.year);
      setViewMonth(parsed.monthIndex);
    }
  }, [value]);

  useEffect(() => {
    if (!open) return undefined;
    const handlePointerDown = (event: MouseEvent) => {
      if (
        containerRef.current &&
        event.target instanceof Node &&
        !containerRef.current.contains(event.target)
      ) {
        setOpen(false);
      }
    };
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setOpen(false);
    };
    document.addEventListener("mousedown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("mousedown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [open]);

  const shiftMonth = (delta: number) => {
    const next = new Date(viewYear, viewMonth + delta, 1);
    setViewYear(next.getFullYear());
    setViewMonth(next.getMonth());
  };

  const todayIso = formatIsoDate(now.getFullYear(), now.getMonth(), now.getDate());
  const cells = buildCalendarCells(viewYear, viewMonth);

  return (
    <div className="date-picker" ref={containerRef}>
      <div className="date-picker-control">
        <input
          id={id}
          type="text"
          className="mono-input"
          value={value}
          placeholder={placeholder}
          maxLength={10}
          autoComplete="off"
          spellCheck={false}
          onFocus={() => setOpen(true)}
          onChange={(event) => onChange(event.target.value)}
        />
        <button
          type="button"
          className="date-picker-trigger"
          aria-label="打开日期选择器"
          aria-expanded={open}
          onClick={() => setOpen((current) => !current)}
        >
          <Icon name="calendar" size={14} />
        </button>
      </div>
      {open && (
        <div className="date-picker-popover" role="dialog" aria-label="选择日期">
          <div className="date-picker-header">
            <span className="date-picker-title">{viewYear} 年 {viewMonth + 1} 月</span>
            <div className="date-picker-nav">
              <button type="button" className="date-picker-nav-btn" aria-label="上个月" onClick={() => shiftMonth(-1)}>‹</button>
              <button type="button" className="date-picker-nav-btn" aria-label="下个月" onClick={() => shiftMonth(1)}>›</button>
            </div>
          </div>
          <div className="date-picker-weekdays">
            {WEEKDAYS.map((day) => <span key={day}>{day}</span>)}
          </div>
          <div className="date-picker-grid">
            {cells.map((cell, idx) => {
              if (!cell) return <span key={`empty-${idx}`} className="date-picker-empty" />;
              const disabled = isDateDisabled(cell.iso, min, max);
              const selected = value === cell.iso;
              const isToday = todayIso === cell.iso;
              return (
                <button
                  key={cell.iso}
                  type="button"
                  disabled={disabled}
                  className={`date-picker-day${selected ? " is-selected" : ""}${isToday ? " is-today" : ""}`}
                  onClick={() => {
                    onChange(cell.iso);
                    setOpen(false);
                  }}
                >
                  {cell.day}
                </button>
              );
            })}
          </div>
          <div className="date-picker-footer">
            <button
              type="button"
              className="date-picker-action"
              onClick={() => {
                onChange("");
                setOpen(false);
              }}
            >
              清除
            </button>
            <button
              type="button"
              className="date-picker-action date-picker-action-accent"
              disabled={isDateDisabled(todayIso, min, max)}
              onClick={() => {
                onChange(todayIso);
                setOpen(false);
              }}
            >
              今天
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
