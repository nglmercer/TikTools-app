export type TourDirection = 'forward' | 'backward';
export type TourTarget = string | (() => Element | null);
export type TourPlacement = 'auto' | 'top' | 'bottom' | 'left' | 'right';
export type TourAlign = 'start' | 'center' | 'end';

export interface TourStepContext {
  direction: TourDirection;
  index: number;
  step: TourStep;
}

/** Automatic demonstration performed after the step is visible. Events are
 * dispatched so Vue/vanilla listeners observe the same input as a user action. */
export type TourDemoAction =
  | { type: 'focus' }
  | { type: 'click' }
  | { type: 'input'; value: string; append?: boolean }
  | { type: 'select'; value: string }
  | { type: 'check'; checked: boolean };

/** User action required before advancing. When `value`/`checked` is omitted,
 * the first matching input/change/click event advances the tour. */
export type TourCompletion =
  | { type: 'click' }
  | { type: 'input'; value?: string }
  | { type: 'select'; value?: string }
  | { type: 'check'; checked?: boolean };

export interface TourStep {
  selector: TourTarget;
  title: string;
  body: string;
  /** Hash route or redirect applied before `prepare`. Hash routes preserve the
   * live tour; full-page redirects reload the document, so the host application
   * must restart/resume the tour after that navigation. */
  navigate?: string | ((context: TourStepContext) => void | Promise<void>);
  /** Runs after `navigate` and before measuring the target. Use it to select
   * tabs, open modals or close editor state. It runs for forward and backward
   * movement, so implementations should be idempotent. */
  prepare?: (context: TourStepContext) => void | Promise<void>;
  /** Extra readiness condition beyond the target existing. Strings are treated
   * as selectors; functions are polled until true. */
  waitFor?: string | (() => boolean);
  /** Maximum wait for async route/tab/modal rendering. Defaults to 2000 ms. */
  timeoutMs?: number;
  /** What to do when the target never appears. Defaults to `skip`. */
  onMissing?: 'skip' | 'stop';
  /** Preferred popover side. `auto` tries bottom, top, right and left. */
  placement?: TourPlacement;
  /** Alignment along the chosen side. Defaults to `center`. */
  align?: TourAlign;
  /** Preformatted progress label for externally controlled guides. */
  progressText?: string;
  /** Trusted HTML used by the host after it has escaped user/catalog copy.
   * Plain `title`/`body` remain text-only; plugin callers should not pass these fields. */
  titleHtml?: string;
  bodyHtml?: string;
  /** Focus behavior after rendering. Defaults to `target` for interactive form
   * steps and `popover` otherwise. */
  focus?: 'target' | 'popover' | 'none';
  /** Automatic demonstration of a click/input/select/check action. */
  perform?: TourDemoAction;
  /** Delay before `perform`, useful so the user can see the highlighted control. */
  performDelayMs?: number;
  /** User action required to advance; the overlay lets pointer events through. */
  completion?: TourCompletion;
  /** Backward-compatible click-to-advance shorthand for `completion: click`. */
  interactive?: boolean;
  /** Poll-based custom advance predicate, checked every 100 ms. */
  advanceWhen?: () => boolean;
}

export interface TourOptions {
  /** ArrowLeft/ArrowRight and Escape keyboard control. Defaults to true. */
  keyboard?: boolean;
  /** Clicking the dimmed overlay ends the guide. Defaults to true. */
  closeOnOverlayClick?: boolean;
  /** Default target wait in milliseconds. Defaults to 2000. */
  defaultTimeoutMs?: number;
  /** Default demonstration delay in milliseconds. Defaults to 150. */
  performDelayMs?: number;
  /** Show a step counter. Defaults to true. */
  progress?: boolean;
  /** Custom progress formatter. */
  formatProgress?: (index: number, total: number) => string;
  /** Called after a target is rendered. */
  onStep?: (index: number, step: TourStep) => void;
  /** Called exactly once: true when the final Done/Next completes the tour. */
  onFinish?: (completed: boolean) => void;
  /** Called for prepare/navigation/runtime errors. Without it errors are logged. */
  onError?: (error: unknown) => void;
  /** Called after a target misses its deadline. Return false when the caller
   * owns recovery; otherwise the step's `onMissing` policy applies. */
  onTargetMissing?: (step: TourStep, index: number) => boolean | void;
  /** Inject the plugin UI utility stylesheet. Host documents compile the same
   * recipes into their own stylesheet and pass false. Defaults to true. */
  injectStyles?: boolean;
  /** Start on step zero immediately. Externally controlled guides pass false
   * and choose the first step with `moveTo`. Defaults to true. */
  autoStart?: boolean;
  /** Let the caller own navigation. Popover controls invoke the callbacks
   * below instead of moving directly. */
  controlled?: boolean;
  /** Show a close button in the popover header. */
  showClose?: boolean;
  /** Accessible label and tooltip for the close button. */
  closeText?: string;
  /** Show/hide footer navigation controls. Both default to true. */
  showNext?: boolean;
  showBack?: boolean;
  /** Additional classes for the popover element. */
  popoverClass?: string;
  /** Animate overlay movement. Defaults to true. */
  animated?: boolean;
  /** Smoothly scroll targets into view. Defaults to true. */
  smoothScroll?: boolean;
  onNextClick?: () => void;
  onBackClick?: () => void;
  onDoneClick?: () => void;
  onCloseClick?: () => void;
}

export interface TourHandle {
  stop(): void;
  active(): boolean;
  current(): number;
  next(): void;
  back(): void;
  /** Resolves true when the last step completes, false when skipped/stopped. */
  finished: Promise<boolean>;
  /** Jump directly to a zero-based step index in externally controlled guides. */
  moveTo(index: number): void;
  /** Re-measure the active target and reposition the overlay. */
  refresh(): void;
  /** Current highlighted element, if a step is rendered. */
  element(): Element | null;
}
