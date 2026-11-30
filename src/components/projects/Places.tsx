// The Projects page's places: the folders and drives it scans. Each can be
// skipped without being removed, shows what its last scan found there, and
// filters the results when clicked. Adding a place never starts a scan.
import { useEffect, useRef, useState } from "react"
import { ChevronDown, Folder, FolderOpen, HardDrive, Layers, X } from "lucide-react"
import type { Drive } from "@/lib/api"
import { bytes, cn } from "@/lib/format"
import { Checkbox, IconButton, InfoTip } from "@/components/ui"

export type Place = {
  path: string
  drive: boolean
  on: boolean
  /** The ticked place that already contains this one, if any. */
  coveredBy: string | null
  /** Found under it by the scans so far; null when not scanned yet. */
  found: { n: number; size: number } | null
}

type Props = {
  places: Place[]
  total: { n: number; size: number } | null
  view: string | null
  setView: (path: string | null) => void
  toggle: (path: string, on: boolean) => void
  remove: (path: string) => void
  addFolder: () => void
  addDrive: (root: string) => void
  drives: Drive[]
  depth: number
  setDepth: (n: number) => void
  busy: boolean
}

/** "C:" becomes "C:\" so a drive scans from its root. */
export const driveRoot = (mount: string) => (/^[A-Za-z]:$/.test(mount) ? mount + "\\" : mount)

const segments = (p: string) => p.split(/[\\/]+/).filter(Boolean)

/** Short names for places: the folder's own name, which a cut-off full path
    would hide. Drives keep their root, and two places with the same name get
    their parent folder too. */
function shortNames(paths: string[]) {
  const name = (p: string, n: number) => (/^[A-Za-z]:\\?$/.test(p) || p === "/" ? p : segments(p).slice(-n).join("\\"))
  const out = new Map<string, string>()
  for (const p of paths) {
    const short = name(p, 1)
    const twin = paths.some((o) => o !== p && name(o, 1).toLowerCase() === short.toLowerCase())
    out.set(p, twin ? name(p, 2) : short)
  }
  return out
}

export function Places({ places, total, view, setView, toggle, remove, addFolder, addDrive, drives, depth, setDepth, busy }: Props) {
  const names = shortNames(places.map((p) => p.path))
  const nameOf = (p: string) => names.get(p) ?? p
  return (
    <aside aria-label="Places" className="flex w-[264px] shrink-0 flex-col rounded-xl border border-border bg-surface p-2">
      <div className="px-2.5 pb-2 pt-1.5 text-[10.5px] font-medium uppercase tracking-[0.09em] text-subtle">Places</div>
      <PlaceButton active={view === null} onClick={() => setView(null)} icon={<Layers size={15} />} label="Everywhere" meta={total ? summary(total) : "Not scanned yet"} />
      <div className="mt-1.5 flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto" data-testid="project-root">
        {places.length === 0 && <p className="m-0 px-2.5 py-2 text-[12.5px] text-subtle">No places yet. Add the folder that holds your repositories.</p>}
        {places.map((p) => (
          <div key={p.path} className="group relative flex items-center gap-1.5 pl-2">
            <Checkbox label={`Scan ${p.path}`} checked={p.on} onChange={(v) => toggle(p.path, v)} />
            <div className="min-w-0 flex-1">
              <PlaceButton
                active={view === p.path}
                onClick={() => setView(p.path)}
                icon={p.drive ? <HardDrive size={15} /> : <Folder size={15} />}
                label={nameOf(p.path)}
                title={p.path}
                mono={p.drive}
                dim={!p.on}
                meta={meta(p, nameOf)}
                fresh={p.on && !p.coveredBy && !p.found}
              />
            </div>
            <IconButton
              label={`Remove ${p.path}`}
              disabled={busy}
              onClick={() => remove(p.path)}
              className="absolute right-1 top-1.5 h-6 w-6 border-transparent bg-transparent opacity-0 group-focus-within:opacity-100 group-hover:opacity-100"
            >
              <X size={12} />
            </IconButton>
          </div>
        ))}
      </div>
      <div className="mt-2 flex flex-col gap-0.5 border-t border-border pt-2">
        <button type="button" onClick={addFolder} disabled={busy} className={addCls}>
          <FolderOpen size={14} />
          Add a folder…
        </button>
        <DriveMenu drives={drives} taken={places.map((p) => p.path)} onPick={addDrive} disabled={busy} />
        <label className="flex items-center gap-2 px-2.5 pb-0.5 pt-1.5 text-[12px] text-muted">
          Depth
          <input
            type="number"
            min={2}
            max={14}
            value={depth}
            onChange={(e) => setDepth(Math.max(2, Math.min(14, Number(e.target.value) || 7)))}
            className="mono h-7 w-14 rounded-md border border-border-strong bg-surface px-2 text-[12px] text-text"
          />
          <span className="text-subtle">folders</span>
          <InfoTip text="How many folders deep to look. Higher finds more nested projects but takes longer, most of all on whole drives." />
        </label>
      </div>
    </aside>
  )
}

const addCls = "flex h-8 w-full items-center gap-2 rounded-lg px-2.5 text-left text-[12.5px] text-muted transition-colors duration-150 hover:bg-hover hover:text-text disabled:opacity-50"

const summary = (f: { n: number; size: number }) => `${f.n} build folder${f.n === 1 ? "" : "s"} · ${bytes(f.size)}`

function meta(p: Place, nameOf: (p: string) => string) {
  if (!p.on) return "Skipped"
  if (p.coveredBy) return `Covered by ${nameOf(p.coveredBy)}`
  if (!p.found) return p.drive ? "Whole drive · not scanned yet" : "Not scanned yet"
  return summary(p.found)
}

function PlaceButton({ active, onClick, icon, label, title, meta, mono, dim, fresh }: { active: boolean; onClick: () => void; icon: React.ReactNode; label: string; title?: string; meta: string; mono?: boolean; dim?: boolean; fresh?: boolean }) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      title={title ?? label}
      className={cn(
        "grid w-full grid-cols-[16px_minmax(0,1fr)] items-center gap-x-2.5 gap-y-0.5 rounded-lg px-2.5 py-2 pr-8 text-left transition-colors duration-150",
        active ? "bg-accent-soft text-accent" : "hover:bg-hover",
        dim && !active && "text-subtle",
      )}
    >
      <span className={cn(!active && "text-muted")}>{icon}</span>
      <span className={cn("truncate text-[12.5px]", mono && "mono")}>{label}</span>
      <span />
      <span className={cn("truncate text-[11.5px]", active ? "text-accent" : fresh ? "font-medium text-accent" : "text-subtle")}>{meta}</span>
    </button>
  )
}

/** Pick one drive to add as a place; drives already listed say so. */
function DriveMenu({ drives, taken, onPick, disabled }: { drives: Drive[]; taken: string[]; onPick: (root: string) => void; disabled: boolean }) {
  const [open, setOpen] = useState(false)
  const box = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!open) return
    const away = (e: MouseEvent) => !box.current?.contains(e.target as Node) && setOpen(false)
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false)
    document.addEventListener("mousedown", away)
    document.addEventListener("keydown", esc)
    return () => {
      document.removeEventListener("mousedown", away)
      document.removeEventListener("keydown", esc)
    }
  }, [open])
  const has = (root: string) => taken.some((t) => t.toLowerCase() === root.toLowerCase())
  return (
    <div ref={box} className="relative">
      <button type="button" aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)} disabled={disabled} className={addCls} data-testid="add-drive">
        <HardDrive size={14} />
        Add a whole drive
        <ChevronDown size={13} className={cn("ml-auto transition-transform duration-150", open && "rotate-180")} />
      </button>
      {open && (
        <div role="menu" aria-label="Drives" className="absolute bottom-full left-0 z-20 mb-1 w-[300px] rounded-xl border border-border bg-surface p-1.5 shadow-[var(--shadow-float)]">
          <div className="px-2.5 pb-1 pt-1.5 text-[10.5px] font-medium uppercase tracking-[0.09em] text-subtle">Scan a whole drive</div>
          {drives.length === 0 && <p className="m-0 px-2.5 py-2 text-[12.5px] text-subtle">No fixed drives found.</p>}
          {drives.map((d) => {
            const root = driveRoot(d.mount)
            const added = has(root)
            return (
              <button
                key={d.mount}
                type="button"
                role="menuitem"
                disabled={added}
                onClick={() => {
                  onPick(root)
                  setOpen(false)
                }}
                className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-[13px] hover:bg-hover disabled:cursor-default disabled:hover:bg-transparent"
              >
                <HardDrive size={15} className="shrink-0 text-muted" />
                <span className="min-w-0 flex-1 truncate">
                  <span className="mono text-[12.5px]">{d.mount}</span>
                  {d.name && <span className="text-[12px] text-subtle"> {d.name}</span>}
                </span>
                <span className={cn("shrink-0 text-[11.5px]", added ? "text-ok" : "text-subtle")}>{added ? "Added" : `${bytes(d.free, 0)} free of ${bytes(d.total, 0)}`}</span>
              </button>
            )
          })}
          <p className="m-0 mt-1 border-t border-border px-2.5 pb-1 pt-2 text-[11.5px] text-subtle">A whole drive takes longer. A folder of repositories is usually enough.</p>
        </div>
      )}
    </div>
  )
}
