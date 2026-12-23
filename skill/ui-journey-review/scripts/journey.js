// Generated from src/viewer/runtime.js via scripts/sync-runtime.mjs — do not edit directly.
(() => {
// A journey is one graph: screenshots, conditions and directed edges.
function mountJourney(root, data, options = {}) {
  if (!root) throw new Error('mountJourney requires a mount container element');
  const standalone = options.standalone === true;
  const syncUrl = options.syncUrl ?? standalone;
  const persistTheme = options.persistTheme ?? standalone;
  const manageTitle = options.documentTitle ?? standalone;
  const rootNode = options.shadowRoot || root.getRootNode?.() || document;
  const isShadow = typeof ShadowRoot !== 'undefined' && rootNode instanceof ShadowRoot;
  const themeHost = options.themeHost || (standalone ? document.documentElement : isShadow ? rootNode.host : root);
  const overlayHost = options.overlayHost || (standalone ? document.body : isShadow ? rootNode : root);
  const getActiveElement = () => (isShadow ? rootNode.activeElement : document.activeElement);
  const ac = new AbortController();
  const { signal } = ac;
  const observers = [];
  const nodeEls = new Map();
  root.classList.add('ujr-root');
  if (!standalone) root.classList.add('is-embedded');
  const make = (tag, props = {}, ...children) => {
    const element = document.createElement(tag);
    for (const [key, value] of Object.entries(props)) {
      if (key.startsWith('on')) element.addEventListener(key.slice(2).toLowerCase(), value);
      else if (key === 'class') element.className = value;
      else element.setAttribute(key, String(value));
    }
    for (const child of children.flat()) if (child != null) element.append(child instanceof Node ? child : document.createTextNode(String(child)));
    return element;
  };
  const svg = (tag, props = {}, ...children) => {
    const element = document.createElementNS('http://www.w3.org/2000/svg', tag);
    for (const [key, value] of Object.entries(props)) element.setAttribute(key, String(value));
    element.append(...children);
    return element;
  };
  // Minimal stroke icons drawn in currentColor.
  const line = {fill:'none', stroke:'currentColor', 'stroke-linecap':'round', 'stroke-linejoin':'round'};
  const ICONS = {
    minus: [14, [['path', {...line, d:'M3.79167 7H10.2083'}]]],
    plus: [14, [['path', {...line, d:'M3.79167 7H10.2083M7 3.79167V10.2083'}]]],
    expand: [14, [['path', {...line, d:'M8.60417 8.60417L11.8125 11.8125M8.60417 5.39583L11.8125 2.1875M11.8125 9.13894V11.8125H9.1389M11.8125 4.86111V2.1875H9.1389M2.1875 9.13894V11.8125H4.86111M2.1875 11.8125L5.39583 8.60417M2.1875 4.86111V2.1875H4.86111M5.39583 5.39583L2.1875 2.1875'}]]],
    arrowLeft: [14, [['path', {...line, d:'M7 11.5208L2.47917 7L7 2.47917M11.5208 7H2.47917'}]]],
    arrowRight: [14, [['path', {...line, d:'M2.47917 7H11.5208M7 2.47917L11.5208 7L7 11.5208'}]]],
    close: [12, [['path', {...line, 'stroke-width':1.2, d:'M3 3L9 9M9 3L3 9'}]]],
    chevron: [12, [['path', {...line, 'stroke-width':.75, d:'M3.375 4.6875L6 7.3125L8.625 4.6875'}]]],
    sun: [14, [['path', {fill:'currentColor', d:'M7 9.625C8.44975 9.625 9.625 8.44975 9.625 7C9.625 5.55025 8.44975 4.375 7 4.375C5.55025 4.375 4.375 5.55025 4.375 7C4.375 8.44975 5.55025 9.625 7 9.625Z'}],
      ['path', {...line, 'stroke-width':1.2, d:'M7 1.12306V2.29845M7 11.7015V12.8769M2.84591 2.84496L3.67456 3.67361M10.3266 10.3263L11.1552 11.1549M1.12308 7H2.29846M11.7018 7H12.8772M3.67456 10.3263L2.84591 11.1549M11.1552 2.84496L10.3266 3.67361'}]]],
    moon: [14, [['path', {fill:'currentColor', opacity:.3, d:'M12.1037 7.27177C12.0505 8.25706 11.7131 9.20586 11.1322 10.0035C10.5513 10.8011 9.75175 11.4133 8.83029 11.7662C7.90883 12.1192 6.90488 12.1976 5.93979 11.9921C4.97469 11.7866 4.08978 11.306 3.39202 10.6083C2.69426 9.91061 2.21353 9.02575 2.00794 8.06068C1.80234 7.09561 1.88069 6.09164 2.2335 5.17015C2.58632 4.24865 3.1985 3.44908 3.99604 2.86808C4.79358 2.28709 5.74234 1.94954 6.72763 1.89625C6.95747 1.88376 7.07779 2.1573 6.95577 2.35196C5.99802 3.88433 5.59498 5.59893 6.998 7.00196C8.40103 8.40499 10.1156 8.00194 11.648 7.04419C11.8432 6.92218 12.1162 7.04192 12.1037 7.27177Z'}]]],
  };
  const icon = name => {
    const [size, shapes] = ICONS[name];
    return svg('svg', {class:`icon icon-${name}`, width:size, height:size, viewBox:`0 0 ${size} ${size}`, 'aria-hidden':'true'},
      ...shapes.map(([tag, props]) => svg(tag, props)));
  };
  try {
    if (!data || data.schemaVersion !== 2 || !data.graph?.nodes?.length) throw new Error('Invalid journey');
    const branches = data.branches || [];
    const nodes = [...data.graph.nodes, ...branches.flatMap(branch => branch.nodes)];
    const ids = new Set(nodes.map(node => node.id));
    if (ids.size !== nodes.length || new Set(branches.map(branch => branch.id)).size !== branches.length) throw new Error('Duplicate id');
    for (const branch of branches) {
      if (!data.graph.nodes.some(node => node.id === branch.from) || !branch.nodes.length || !branch.bounds ||
          !['x', 'y', 'width', 'height'].every(key => Number.isFinite(branch.bounds[key])) ||
          branch.bounds.width <= 0 || branch.bounds.height <= 0) throw new Error('Invalid branch');
    }
    for (const node of nodes) {
      if (node.kind === 'screen' && !data.screens[node.screen]) throw new Error('Unknown screenshot');
    }
    for (const edge of [...data.graph.edges, ...branches.flatMap(branch => branch.edges)]) if (!ids.has(edge.from) || !ids.has(edge.to) || edge.points.length < 2) throw new Error('Unknown edge');
  } catch {
    root.classList.remove('is-loading');
    root.replaceChildren(make('p', {class:'journey-failure'}, 'Journey unavailable'));
    return { destroy() { ac.abort(); } };
  }

  // Motion primitives: strong ease-out and critically-damped (zero-overshoot) linear() spring.
  const EASE_OUT = 'cubic-bezier(0.23, 1, 0.32, 1)';
  const SPRING_SNAPPY = CSS.supports('animation-timing-function', 'linear(0, 1)')
    ? 'linear(0, 0.068 5%, 0.209 10%, 0.365 15%, 0.507 20%, 0.629 25%, 0.725 30%, 0.797 35%, 0.852 40%, 0.925 50%, 0.964 60%, 0.982 70%, 0.992 80%, 0.998 90%, 1)'
    : EASE_OUT;
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const clamp = (value, min, max) => Math.max(min, Math.min(max, value));

  if (manageTitle) document.title = data.title;
  // The pill shows only "Zoom"; the current scale stays available to assistive technology.
  const zoomValue = make('span', {class:'sr-only zoom-value', id:'zoom-value'}, '100%');
  const zoomOut = make('button', {class:'zoom-step', type:'button', 'aria-label':'Zoom out', title:'Zoom out', 'aria-describedby':'zoom-value'}, icon('minus'));
  const zoomIn = make('button', {class:'zoom-step', type:'button', 'aria-label':'Zoom in', title:'Zoom in', 'aria-describedby':'zoom-value'}, icon('plus'));
  const fit = make('button', {class:'fit-control', type:'button', 'aria-label':'Fit to screen', title:'Fit to screen'}, icon('expand'));
  const viewport = make('section', {class:'journey-viewport', tabindex:'0', 'aria-label':'User journey canvas. Drag, scroll, or use arrow keys to explore.'});
  const canvas = make('div', {class:'journey-canvas'});
  viewport.append(canvas);
  const announcement = make('span', {class:'sr-only', 'aria-live':'polite'});
  let theme = options.theme === 'dark' ? 'dark' : options.theme === 'light' ? 'light' : 'light';
  if (!options.theme && persistTheme) {
    try { theme = localStorage.getItem('journey-theme') === 'dark' ? 'dark' : 'light'; } catch {}
  }
  themeHost.dataset.theme = theme;
  const themeButtons = [];
  const imageBindings = [];
  const variantFor = (screen, target = theme) => screen.variants?.[target] || screen;
  // Card shape follows the capture's platform: the screen's own, else the journey's, else a portrait capture is mobile.
  const platformFor = screen => screen.platform || data.platform || (screen.variants?.light?.height > screen.variants?.light?.width ? 'mobile' : 'desktop-web');
  const setLqip = (el, variant) => {
    if (!el) return;
    if (Number.isInteger(variant?.lqip)) el.style.setProperty('--lqip', String(variant.lqip));
    else el.style.removeProperty('--lqip');
  };
  const decodeImage = img => {
    if (!img) return Promise.resolve();
    if (img.complete && img.naturalWidth > 0) return img.decode ? img.decode().catch(() => {}) : Promise.resolve();
    if (img.decode) return img.decode().catch(() => {});
    return new Promise(resolve => {
      const prevLoad = img.onload, prevErr = img.onerror;
      const done = () => resolve();
      img.onload = e => { prevLoad?.(e); done(); };
      img.onerror = e => { prevErr?.(e); done(); };
    });
  };
  function createLayerImage(binding, targetTheme, {priority = 'low', standby = false} = {}) {
    if (binding.layers[targetTheme]) return binding.layers[targetTheme];
    const variant = variantFor(binding.screen, targetTheme);
    const img = make('img', {
      src: variant.src,
      alt: standby ? '' : binding.node.title,
      width: variant.width,
      height: variant.height,
      decoding: 'async',
      fetchpriority: priority,
      draggable: 'false',
      class: standby ? 'screen-layer is-standby' : 'screen-layer is-active',
      'data-layer': targetTheme,
      ...(standby ? {'aria-hidden': 'true'} : {}),
    });
    if (!standby && !img.complete) {
      img.dataset.loading = 'true';
      const reveal = () => delete img.dataset.loading;
      img.onload = reveal;
      img.onerror = () => {
        reveal();
        if (theme === targetTheme) markBindingFailed(binding);
      };
    } else {
      img.onerror = () => {
        if (theme === targetTheme) markBindingFailed(binding);
      };
    }
    binding.layers[targetTheme] = img;
    return img;
  }
  function markBindingFailed(binding) {
    if (!binding.button || binding.failed) return;
    binding.failed = true;
    binding.button.dataset.failed = 'true';
    binding.button.setAttribute('aria-label', `Retry loading: ${binding.node.title}`);
    binding.button.replaceChildren(document.createTextNode('Screenshot unavailable · Click to retry'));
  }
  function restoreBindingLayers(binding) {
    if (!binding.button) return;
    binding.failed = false;
    binding.button.removeAttribute('data-failed');
    binding.button.setAttribute('aria-label', `Enlarge: ${binding.node.title}`);
    const ordered = [binding.layers[theme], binding.layers[theme === 'light' ? 'dark' : 'light']].filter(Boolean);
    binding.button.replaceChildren(...ordered);
  }
  // Zero-DOM-churn dual-layer swap: never detaches mounted <img> elements or mutates .src during normal theme switches.
  function switchBindingToTheme(binding, nextTheme) {
    const prevTheme = nextTheme === 'light' ? 'dark' : 'light';
    const nextVariant = variantFor(binding.screen, nextTheme);
    setLqip(binding.button, nextVariant);
    const nextImg = createLayerImage(binding, nextTheme, {priority: isNodeInViewport(binding.node, 160) ? 'high' : 'low', standby: false});
    const prevImg = binding.layers[prevTheme];
    if (binding.failed) {
      restoreBindingLayers(binding);
    } else if (binding.button && !nextImg.isConnected) {
      binding.button.append(nextImg);
    }
    nextImg.classList.add('is-active');
    nextImg.classList.remove('is-standby');
    nextImg.alt = binding.node.title;
    nextImg.removeAttribute('aria-hidden');
    if (prevImg) {
      prevImg.classList.remove('is-active');
      prevImg.classList.add('is-standby');
      prevImg.alt = '';
      prevImg.setAttribute('aria-hidden', 'true');
    }
  }
  // Light / Dark as two pressed-state icon buttons in the header, with hover/focus intent escalation.
  function themeSwitch() {
    const option = (value, label, iconName) => {
      const button = make('button', {
        class: 'control theme-option',
        type: 'button',
        'aria-label': label,
        title: label,
        'aria-pressed': String(theme === value),
        onClick: event => { if (theme !== value) setTheme(value, {animate:true, originEvent:event}); },
      }, icon(iconName));
      themeButtons.push({button, value});
      return button;
    };
    const group = make('div', {class:'theme-switch', role:'group', 'aria-label':'Theme'},
      option('light', 'Light', 'sun'), option('dark', 'Dark', 'moon'));
    const escalate = () => escalateOppositeThemeWarmup();
    group.addEventListener('pointerenter', escalate, {passive:true});
    group.addEventListener('focusin', escalate, {passive:true});
    return group;
  }
  function applyTheme(next) {
    const prev = theme;
    theme = next;
    themeHost.dataset.theme = theme;
    if (persistTheme) { try { localStorage.setItem('journey-theme', theme); } catch {} }
    for (const {button, value} of themeButtons) button.setAttribute('aria-pressed', String(theme === value));
    for (const binding of imageBindings) switchBindingToTheme(binding, theme);
    if (detail.node) {
      const variant = variantFor(data.screens[detail.node.screen], theme);
      setLqip(imageFrame, variant);
      fullImage.width = variant.width; fullImage.height = variant.height;
      fullImage.src = variant.src;
    }
    drawMinimap();
    if (prev !== theme) {
      options.onThemeChange?.(theme);
      scheduleOppositeThemeWarmup(220);
    }
  }
  let themeSwitchSeq = 0;
  let activeThemeTransition = null;
  function skipActiveThemeTransition() {
    if (!activeThemeTransition) return;
    const t = activeThemeTransition;
    activeThemeTransition = null;
    try { t.skipTransition?.(); } catch {}
  }
  function animateThemeIcon(next) {
    if (reducedMotion.matches) return;
    for (const {button, value} of themeButtons) {
      if (value === next) {
        button.querySelector('.icon')?.animate([
          {transform:'scale(0.75) rotate(-18deg)'},
          {transform:'scale(1) rotate(0deg)'},
        ], {duration:320, easing:SPRING_SNAPPY});
      }
    }
  }
  function setTheme(next, {animate = false, originEvent = null} = {}) {
    if (next !== 'light' && next !== 'dark') return;
    if (next === theme) return;
    const seq = ++themeSwitchSeq;
    skipActiveThemeTransition();
    // Non-animated or reduced-motion switches stay synchronous (important for programmatic callers & accessibility).
    if (!animate || reducedMotion.matches) {
      applyTheme(next);
      return;
    }
    animateThemeIcon(next);
    // Feature cascade: Chrome 147+ element-scoped View Transition (embedded) -> Document View Transition Level 2 (standalone).
    const useScopedVt = !standalone && typeof root.startViewTransition === 'function';
    const useDocVt = standalone && typeof document.startViewTransition === 'function';
    if (!useScopedVt && !useDocVt) {
      applyTheme(next);
      return;
    }
    const vtTarget = useScopedVt ? root : document.documentElement;
    const vtPseudo = useScopedVt ? '::view-transition-new(ujr-theme)' : '::view-transition-new(root)';
    const originBtn = originEvent?.currentTarget || themeButtons.find(b => b.value === next)?.button;
    const rect = originBtn?.getBoundingClientRect?.();
    const hostRect = useScopedVt ? root.getBoundingClientRect() : {left:0, top:0, width:window.innerWidth, height:window.innerHeight};
    const x = rect ? (rect.left + rect.width / 2 - hostRect.left) : hostRect.width - 28;
    const y = rect ? (rect.top + rect.height / 2 - hostRect.top) : 20;
    const endRadius = Math.ceil(Math.hypot(Math.max(x, hostRect.width - x), Math.max(y, hostRect.height - y)));

    // Pre-decode currently visible cards (and open detail image) behind an 80ms barrier before capturing new snapshot.
    const decodeBarrier = () => {
      const pending = [];
      for (const binding of imageBindings) {
        if (!isNodeInViewport(binding.node, 160)) continue;
        const img = createLayerImage(binding, next, {priority:'high', standby:true});
        pending.push(decodeImage(img));
      }
      if (detail.node) {
        const variant = variantFor(data.screens[detail.node.screen], next);
        pending.push(warmUrlToCache(variant.src, 'high'));
      }
      if (!pending.length) return Promise.resolve();
      return Promise.race([
        Promise.all(pending),
        new Promise(resolve => setTimeout(resolve, 80)),
      ]);
    };

    const cleanupVt = () => {
      if (activeThemeTransition === transition) activeThemeTransition = null;
      delete themeHost.dataset.themeSwitching;
      if (useScopedVt) root.style.removeProperty('view-transition-name');
    };

    const runUpdate = async () => {
      if (seq !== themeSwitchSeq) return;
      await decodeBarrier();
      if (seq !== themeSwitchSeq) return;
      themeHost.dataset.themeSwitching = '1';
      applyTheme(next);
    };

    if (useScopedVt) root.style.viewTransitionName = 'ujr-theme';
    let transition = null;
    try {
      if (useScopedVt) {
        transition = root.startViewTransition(runUpdate);
      } else {
        try {
          transition = document.startViewTransition({update: runUpdate, types: ['theme-switch']});
        } catch {
          transition = document.startViewTransition(runUpdate);
        }
      }
    } catch {
      cleanupVt();
      applyTheme(next);
      return;
    }
    activeThemeTransition = transition;
    transition?.ready?.then(() => {
      if (seq !== themeSwitchSeq || activeThemeTransition !== transition) return;
      try {
        vtTarget.animate(
          {clipPath: [`circle(0px at ${x.toFixed(1)}px ${y.toFixed(1)}px)`, `circle(${endRadius}px at ${x.toFixed(1)}px ${y.toFixed(1)}px)`]},
          {duration: 300, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', pseudoElement: vtPseudo},
        );
      } catch {}
    }, () => {});
    transition?.finished?.then(cleanupVt, cleanupVt);
  }
  const headerActions = make('div', {class:'header-actions'});
  const installButton = data.install ? (() => {
    const status = make('span', {class:'header-install-status'}, 'Copy');
    const swapLabel = text => {
      if (reducedMotion.matches) { status.textContent = text; return; }
      status.classList.add('is-swapping');
      status.textContent = text;
      requestAnimationFrame(() => status.classList.remove('is-swapping'));
    };
    const button = make('button', {class:'control header-install', type:'button', 'aria-label':`Copy install command: ${data.install}`, title:data.install, onClick:async () => {
      clearTimeout(button.timer);
      let label = 'Copied';
      try { await navigator.clipboard.writeText(data.install); }
      catch { label = 'Copy failed'; }
      swapLabel(label);
      announcement.textContent = `${label} install command`;
      button.timer = setTimeout(() => swapLabel('Copy'), 1600);
    }}, make('span', {class:'header-install-cmd'}, data.install), status);
    return button;
  })() : null;
  const repoLink = data.repo && /^https:\/\/\S+$/.test(data.repo)
    ? make('a', {class:'control header-repo', href:data.repo, target:'_blank', rel:'noopener noreferrer'}, 'GitHub ↗')
    : null;
  headerActions.append(...[installButton, repoLink, themeSwitch()].filter(Boolean));
  const header = make('header', {class:'journey-header'}, make('div', {class:'journey-title'}, make('h1', {}, data.title), data.subtitle ? make('span', {}, data.subtitle) : null), headerActions);
  const minimapCanvas = make('canvas', {'aria-hidden':'true'});
  const minimap = make('div', {class:'canvas-minimap is-hidden', role:'region', 'aria-label':'Canvas minimap. Click or drag to navigate.'}, minimapCanvas);
  const canvasRegion = make('div', {class:'canvas-region'}, viewport, minimap,
    make('div', {class:'canvas-controls'},
      make('div', {class:'zoom-controls', role:'group', 'aria-label':'Canvas zoom'}, zoomOut, make('span', {class:'zoom-label', 'aria-hidden':'true'}, 'Zoom'), zoomValue, zoomIn), fit));
  const existingLoader = root.querySelector('.journey-loader');
  const loaderEl = existingLoader || make('div', {class:'journey-loader', role:'status', 'aria-live':'polite'},
    make('header', {class:'journey-header'},
      make('div', {class:'journey-title'},
        make('p', {class:'loader-label'}, 'Loading journey...'),
        make('span', {class:'loader-progress'}, '0%'))));
  const loaderProgress = loaderEl.querySelector('.loader-progress');
  let initialLoadSettled = false;
  let initialLoadCapTimer = 0;
  function finishInitialLoader(immediate = false) {
    if (initialLoadSettled) return;
    initialLoadSettled = true;
    clearTimeout(initialLoadCapTimer);
    initialLoadCapTimer = 0;
    if (loaderProgress) loaderProgress.textContent = '100%';
    root.classList.remove('is-loading');
    // Start warming opposite-theme layers only after the active viewport settles so initial bandwidth is uncontested.
    scheduleOppositeThemeWarmup(180);
    if (immediate || reducedMotion.matches || !loaderEl.isConnected) {
      loaderEl.remove();
      return;
    }
    const anim = loaderEl.animate([{opacity:1}, {opacity:0}], {duration:220, easing:EASE_OUT, fill:'forwards'});
    anim.onfinish = () => loaderEl.remove();
    anim.oncancel = () => loaderEl.remove();
  }
  function trackInitialLoad() {
    syncViewportMetrics();
    const activeImgs = imageBindings
      .filter(b => isNodeInViewport(b.node, 240))
      .map(b => b.layers[theme])
      .filter(Boolean);
    const imgs = activeImgs.length ? activeImgs : imageBindings.slice(0, 3).map(b => b.layers[theme]).filter(Boolean);
    const total = imgs.length;
    if (!total) { finishInitialLoader(true); return; }
    let done = imgs.filter(img => img.complete).length;
    if (done >= total) { finishInitialLoader(true); return; }
    root.classList.add('is-loading');
    // Cap the veil at 850ms (< 1s) so slow networks reveal the pure-CSS --lqip canvas immediately.
    initialLoadCapTimer = setTimeout(() => finishInitialLoader(false), 850);
    const update = () => {
      const pct = done >= total ? 100 : Math.min(99, Math.round(15 + (done / total) * 85));
      if (loaderProgress) loaderProgress.textContent = `${pct}%`;
      if (done >= total) finishInitialLoader(false);
    };
    update();
    for (const img of imgs) {
      if (img.complete) continue;
      const onDone = () => { done++; update(); };
      img.addEventListener('load', onDone, {once:true});
      img.addEventListener('error', onDone, {once:true});
    }
  }
  root.replaceChildren(header, canvasRegion, announcement, loaderEl);

  // ---------------------------------------------------------------------------
  // Full-Window Detail Viewer & Tactile 3D Focus Wheel
  // ---------------------------------------------------------------------------
  // The detail is a full-window viewer: a rotary focus wheel of every screen,
  // the enlarged screenshot (morphed via Shared-Element Spring FLIP), and
  // Prev / branch actions / Next below it.
  const dialogTitle = make('h2', {id:'screen-dialog-title', class:'sr-only'});
  const dialogStatus = make('p', {class:'sr-only', id:'detail-status'});
  const detailVeil = make('div', {class:'detail-veil', 'aria-hidden':'true'});
  // Narrow windows hide the outline; this caption repeats the open screen's title and state there.
  const caption = make('p', {class:'detail-caption', 'aria-hidden':'true'});
  const fullImage = make('img', {draggable:'false'});
  const imageFrame = make('div', {class:'dialog-image smooth-corners'}, fullImage);
  const dialogActions = make('div', {class:'dialog-actions'});
  // Main-path screens in graph order, each followed by the screens of the branches it opens.
  const sequence = [];
  for (const node of data.graph.nodes) {
    if (node.kind === 'screen') sequence.push({node, depth:0});
    for (const branch of (data.branches || []).filter(branch => branch.from === node.id))
      for (const item of branch.nodes) if (item.kind === 'screen') sequence.push({node:item, depth:1});
  }
  const outlineItems = new Map(sequence.map(({node, depth}, index) => [node.id, make('li', {class:`outline-entry depth-${depth}`, 'data-index':index},
    make('button', {class:'outline-item', type:'button', onClick:() => {
      if (wheel.suppressClick) { wheel.suppressClick = false; return; }
      switchDetail(node);
    }}, node.title))]));
  const outlineList = make('ol', {}, ...outlineItems.values());
  const outline = make('nav', {class:'detail-outline', 'aria-label':'Screens'}, outlineList);
  const step = (label, iconName, offset) => {
    const parts = [make('span', {class:'detail-step-icon'}, icon(iconName)), make('span', {}, label)];
    return make('button', {class:'control detail-step', type:'button', onClick:() => {
      const index = sequence.findIndex(entry => entry.node.id === detail.node?.id);
      if (sequence[index + offset]) switchDetail(sequence[index + offset].node);
    }}, ...(offset < 0 ? parts : parts.reverse()));
  };
  const previous = step('Prev', 'arrowLeft', -1), next = step('Next', 'arrowRight', 1);
  const detailStage = make('div', {class:'detail-stage'}, imageFrame);
  const bar = make('div', {class:'detail-bar'}, previous, dialogActions, next);
  const dialog = make('dialog', {class:'image-dialog', 'aria-labelledby':'screen-dialog-title', 'aria-describedby':'detail-status'}, detailVeil, dialogTitle, dialogStatus, outline, detailStage, caption, bar);
  overlayHost.append(dialog);
  dialog.addEventListener('click', event => {
    // The second click of a double-click that opened the detail is not a dismissal.
    if (event.detail < 2 && [dialog, detailStage].includes(event.target)) closeDetail();
  });
  let lastDetailRect = null;
  const updateDetailScale = () => {
    if (detail.node && imageFrame.offsetWidth) {
      dialog.style.setProperty('--detail-scale', String(imageFrame.offsetWidth / (detail.node.width || 160)));
      if (dialog.open && !detailFlipActive) lastDetailRect = imageFrame.getBoundingClientRect();
    }
  };
  const detailResizeObs = new ResizeObserver(updateDetailScale);
  detailResizeObs.observe(imageFrame);
  observers.push(detailResizeObs);
  fullImage.addEventListener('load', updateDetailScale);

  // ---------------------------------------------------------------------------
  // Virtual Camera & Physics Engine
  // ---------------------------------------------------------------------------
  const MIN_SCALE = 0.05;
  const MAX_SCALE = 4;
  const ZOOM_STEP = 1.25;
  const RUBBER_COEFF = 0.55;
  const DECEL = 0.997;              // Apple UIScrollView-style per-ms decay
  const LN_DECEL = Math.log(DECEL);
  const BOUND_OMEGA = 0.015;        // Critically damped boundary spring (rad/ms)
  const ZOOM_OMEGA = 0.022;         // Snappy focal-locked log-zoom spring
  const PAN_OMEGA = 0.018;          // Keyboard/impulse pan spring
  const WHEEL_FOLLOW_K = 0.032;     // Direct first-order tracking during scroll (zero overshoot)
  const WHEEL_SETTLE_K = 0.020;     // Weighted zero-bounce settle to detent / clicked item
  const WHEEL_RUBBER = 0.45;        // Tight, grounded overscroll resistance at list ends (~8px max)
  const WHEEL_DECEL = 0.990;        // Calm drag-flick decay
  const LN_WHEEL_DECEL = Math.log(WHEEL_DECEL);
  const FLING_MIN_SPEED = 0.08;     // px/ms threshold to launch inertial glide
  const MAX_FLING_SPEED = 4.5;      // px/ms ceiling
  const FLY_RHO = 1.42;             // van Wijk & Nuij (2003) optimal rho

  let view = data.graph;
  const expanded = new Set();
  const returnViews = new Map();
  // The canvas opens at 100% from its top-left corner; only Fit to screen makes it follow the window.
  const cam = {x:0, y:0, scale:1};
  let fitting = false;
  let vpWidth = 0, vpHeight = 0, vpLeft = 0, vpTop = 0;
  let lastZoomText = '', lastZoomOutDisabled = null, lastZoomInDisabled = null;
  const branchRegionRects = new Map();
  const renderedPos = new Map();
  const spineNodeIds = new Set(data.graph.nodes.map(node => node.id));

  function syncViewportMetrics() {
    const rect = viewport.getBoundingClientRect();
    vpWidth = viewport.clientWidth || rect.width;
    vpHeight = viewport.clientHeight || rect.height;
    vpLeft = rect.left;
    vpTop = rect.top;
  }
  syncViewportMetrics();

  function cameraBounds(scale = cam.scale) {
    const contentW = view.width * scale;
    const contentH = view.height * scale;
    const keepX = Math.min(contentW * 0.5, Math.max(80, vpWidth * 0.25));
    const keepY = Math.min(contentH * 0.5, Math.max(80, vpHeight * 0.25));
    return {
      minX: keepX - contentW,
      maxX: vpWidth - keepX,
      minY: keepY - contentH,
      maxY: vpHeight - keepY,
    };
  }

  // Apple WWDC "Designing Fluid Interfaces" non-linear rubber-band & exact inverse.
  function rubberBand(overflow, dim) {
    const d = Math.max(dim, 0.001);
    return (overflow * d * RUBBER_COEFF) / (d + RUBBER_COEFF * overflow);
  }
  function unrubberBand(offset, dim) {
    const d = Math.max(dim, 0.001);
    const clamped = Math.min(offset, d * 0.94);
    return (clamped * d) / (RUBBER_COEFF * (d - clamped));
  }
  function applyRubber(raw, min, max, dim) {
    if (raw < min) return min - rubberBand(min - raw, dim);
    if (raw > max) return max + rubberBand(raw - max, dim);
    return raw;
  }
  function invertRubber(pos, min, max, dim) {
    if (pos < min) return min - unrubberBand(min - pos, dim);
    if (pos > max) return max + unrubberBand(pos - max, dim);
    return pos;
  }

  // Exact analytical critically-damped spring: x'' + 2*w*x' + w^2*(x - target) = 0.
  function stepSpring(x, v, target, omega, dt) {
    const dx = x - target;
    const exp = Math.exp(-omega * dt);
    const a = v + omega * dx;
    return [target + (dx + a * dt) * exp, (v - a * omega * dt) * exp];
  }

  // ---------------------------------------------------------------------------
  // Smooth Elastic Focus List Physics (Left Detail Scrubber)
  // ---------------------------------------------------------------------------
  const wheelEntries = [...outlineItems.values()];
  const WHEEL_STEP = 28;
  const WHEEL_GAP = 14;
  const wheel = {
    pos: 0,
    vel: 0,
    target: 0,
    rawTarget: 0,
    activeH: 22,
    curActiveH: 22,
    syncOnGlide: false,
    settleK: WHEEL_SETTLE_K,
    mode: 'idle',
    raf: 0,
    last: 0,
    snapTimer: 0,
    scrub: null,
    samples: [],
    lastSwitchAt: 0,
    suppressClick: false,
  };

  function maxWheelIndex() { return Math.max(0, sequence.length - 1); }

  function renderWheel() {
    if (!sequence.length) return;
    const cushion = Math.max(0, (wheel.curActiveH / 2) + WHEEL_GAP + 10 - WHEEL_STEP);
    for (let i = 0; i < wheelEntries.length; i++) {
      const entry = wheelEntries[i];
      const d = i - wheel.pos;
      const absD = Math.abs(d);
      const y = d * WHEEL_STEP + Math.sign(d) * Math.min(1, absD) * cushion;
      const op = absD > 7 ? 0 : Math.max(0.22, 1 - absD * 0.14);
      entry.style.transform = `translate3d(0, calc(-50% + ${y.toFixed(2)}px), 0)`;
      entry.style.opacity = op.toFixed(3);
      entry.style.pointerEvents = op < 0.15 ? 'none' : '';
    }
  }

  function stopWheelMotion() {
    wheel.mode = 'idle';
    wheel.vel = 0;
    clearTimeout(wheel.snapTimer);
    wheel.snapTimer = 0;
    if (wheel.raf) { cancelAnimationFrame(wheel.raf); wheel.raf = 0; }
  }

  function scheduleWheelFrame() {
    if (wheel.raf) return;
    wheel.raf = requestAnimationFrame(stepWheel);
  }

  function syncDetailToWheelIndex(index) {
    const clamped = clamp(Math.round(index), 0, maxWheelIndex());
    const entry = sequence[clamped];
    if (entry && dialog.open && detail.node?.id !== entry.node.id) {
      switchDetail(entry.node, {fromWheel:true});
    }
  }

  function springWheelTo(targetIndex, {animate = true} = {}) {
    const target = clamp(targetIndex, 0, maxWheelIndex());
    wheel.target = target;
    wheel.rawTarget = target;
    clearTimeout(wheel.snapTimer);
    wheel.snapTimer = 0;
    if (!animate || reducedMotion.matches || (Math.abs(wheel.pos - target) < 0.002 && Math.abs(wheel.curActiveH - wheel.activeH) < 0.5)) {
      stopWheelMotion();
      wheel.pos = target;
      wheel.curActiveH = wheel.activeH;
      renderWheel();
      return;
    }
    wheel.mode = 'glide';
    wheel.syncOnGlide = false;
    wheel.settleK = WHEEL_SETTLE_K;
    wheel.vel = 0;
    wheel.last = performance.now();
    scheduleWheelFrame();
  }

  function stepWheel(now) {
    wheel.raf = 0;
    if (wheel.mode === 'idle') return;
    const dt = clamp(now - wheel.last, 1, 32);
    wheel.last = now;
    const maxIdx = maxWheelIndex();
    wheel.curActiveH += (wheel.activeH - wheel.curActiveH) * (1 - Math.exp(-0.022 * dt));

    if (wheel.mode === 'inertia') {
      const out = wheel.pos < 0 || wheel.pos > maxIdx;
      if (out) {
        const edge = clamp(wheel.pos, 0, maxIdx);
        wheel.mode = 'glide';
        wheel.target = wheel.rawTarget = edge;
        wheel.settleK = WHEEL_SETTLE_K;
        wheel.syncOnGlide = false;
        wheel.vel = 0;
      } else {
        const decay = Math.pow(WHEEL_DECEL, dt);
        wheel.pos += wheel.vel * (decay - 1) / LN_WHEEL_DECEL;
        wheel.vel *= decay;
        syncDetailToWheelIndex(wheel.pos);
        if (Math.abs(wheel.vel) < 0.0022) {
          const target = clamp(Math.round(wheel.pos), 0, maxIdx);
          syncDetailToWheelIndex(target);
          wheel.mode = 'glide';
          wheel.syncOnGlide = false;
          wheel.settleK = WHEEL_SETTLE_K;
          wheel.target = wheel.rawTarget = target;
          wheel.vel = 0;
        }
      }
      renderWheel();
      if (wheel.mode !== 'idle') scheduleWheelFrame();
      return;
    }

    if (wheel.mode === 'glide') {
      // First-order exponential ease: weighted, silky, and mathematically zero-overshoot.
      const alpha = 1 - Math.exp(-wheel.settleK * dt);
      wheel.pos += (wheel.target - wheel.pos) * alpha;
      if (wheel.syncOnGlide) syncDetailToWheelIndex(wheel.pos);
      if (Math.abs(wheel.pos - wheel.target) < 0.002 && Math.abs(wheel.curActiveH - wheel.activeH) < 0.5) {
        wheel.pos = wheel.target;
        wheel.curActiveH = wheel.activeH;
        wheel.mode = 'idle';
      }
      renderWheel();
      if (wheel.mode !== 'idle') scheduleWheelFrame();
    }
  }

  function scrubWheelBy(deltaIndex) {
    clearTimeout(wheel.snapTimer);
    const maxIdx = maxWheelIndex();
    if (wheel.mode === 'idle') wheel.rawTarget = wheel.pos;
    // Clamp excess overscroll so scrolling hard against an end never accumulates debt.
    wheel.rawTarget = clamp(wheel.rawTarget + deltaIndex, -0.9, maxIdx + 0.9);
    const raw = wheel.rawTarget;
    if (raw < 0) wheel.target = -rubberBand(-raw, WHEEL_RUBBER);
    else if (raw > maxIdx) wheel.target = maxIdx + rubberBand(raw - maxIdx, WHEEL_RUBBER);
    else wheel.target = raw;
    if (reducedMotion.matches) {
      const detent = clamp(Math.round(wheel.target), 0, maxIdx);
      wheel.pos = wheel.target = wheel.rawTarget = detent;
      wheel.curActiveH = wheel.activeH;
      syncDetailToWheelIndex(detent);
      renderWheel();
      return;
    }
    wheel.syncOnGlide = true;
    wheel.settleK = WHEEL_FOLLOW_K;
    if (wheel.mode !== 'glide') {
      wheel.mode = 'glide';
      wheel.last = performance.now();
    }
    scheduleWheelFrame();
    wheel.snapTimer = setTimeout(() => {
      wheel.snapTimer = 0;
      const detent = clamp(Math.round(wheel.target), 0, maxWheelIndex());
      wheel.target = wheel.rawTarget = detent;
      wheel.syncOnGlide = true;
      wheel.settleK = WHEEL_SETTLE_K;
      if (wheel.mode !== 'glide') {
        wheel.mode = 'glide';
        wheel.last = performance.now();
      }
      scheduleWheelFrame();
    }, 105);
  }

  // Direct pointer drag-scrub on the left focus list with calm inertia + zero-bounce detent.
  outline.addEventListener('pointerdown', event => {
    if (!dialog.open || (event.pointerType === 'mouse' && event.button !== 0)) return;
    stopWheelMotion();
    wheel.suppressClick = false;
    const maxIdx = maxWheelIndex();
    const rawPos = wheel.pos < 0 ? -unrubberBand(-wheel.pos, WHEEL_RUBBER) : wheel.pos > maxIdx ? maxIdx + unrubberBand(wheel.pos - maxIdx, WHEEL_RUBBER) : wheel.pos;
    wheel.scrub = {id:event.pointerId, startY:event.clientY, lastY:event.clientY, rawPos, active:false};
    wheel.samples = [{y:event.clientY, t:performance.now()}];
  });
  outline.addEventListener('pointermove', event => {
    const s = wheel.scrub;
    if (!s || s.id !== event.pointerId) return;
    if (event.pointerType === 'mouse' && !(event.buttons & 1)) { wheel.scrub = null; outline.classList.remove('is-scrubbing'); return; }
    if (!s.active) {
      if (Math.abs(event.clientY - s.startY) < 4) return;
      s.active = true;
      try { outline.setPointerCapture(event.pointerId); } catch {}
      outline.classList.add('is-scrubbing');
    }
    event.preventDefault();
    const dy = event.clientY - s.lastY;
    s.lastY = event.clientY;
    s.rawPos -= dy / 36;
    const maxIdx = maxWheelIndex();
    if (s.rawPos < 0) wheel.pos = -rubberBand(-s.rawPos, WHEEL_RUBBER);
    else if (s.rawPos > maxIdx) wheel.pos = maxIdx + rubberBand(s.rawPos - maxIdx, WHEEL_RUBBER);
    else wheel.pos = s.rawPos;
    const now = event.timeStamp || performance.now();
    wheel.samples.push({y:event.clientY, t:now});
    while (wheel.samples.length > 2 && wheel.samples[0].t < now - 90) wheel.samples.shift();
    syncDetailToWheelIndex(wheel.pos);
    renderWheel();
  });
  const endWheelScrub = event => {
    const s = wheel.scrub;
    if (!s || s.id !== event.pointerId) return;
    if (outline.hasPointerCapture(event.pointerId)) {
      try { outline.releasePointerCapture(event.pointerId); } catch {}
    }
    wheel.scrub = null;
    outline.classList.remove('is-scrubbing');
    if (!s.active) return;
    wheel.suppressClick = true;
    const now = event.timeStamp || performance.now();
    let vel = 0;
    if (wheel.samples.length >= 3 && now - wheel.samples.at(-1).t < 85) {
      const dt = wheel.samples.at(-1).t - wheel.samples[0].t;
      if (dt >= 16) vel = clamp(-((wheel.samples.at(-1).y - wheel.samples[0].y) / 36) / dt, -0.025, 0.025);
    }
    wheel.samples.length = 0;
    if (!reducedMotion.matches && Math.abs(vel) > 0.003) {
      wheel.mode = 'inertia';
      wheel.vel = vel;
      wheel.last = performance.now();
      scheduleWheelFrame();
    } else {
      const detent = clamp(Math.round(wheel.pos), 0, maxWheelIndex());
      syncDetailToWheelIndex(detent);
      springWheelTo(detent, {animate:true});
    }
  };
  outline.addEventListener('pointerup', endWheelScrub);
  outline.addEventListener('pointercancel', endWheelScrub);
  outline.addEventListener('lostpointercapture', endWheelScrub);

  // ---------------------------------------------------------------------------
  // Shared-Element Spring FLIP Morph (Open & Reverse-Close)
  // ---------------------------------------------------------------------------
  let detailFlipActive = false;
  let activeGhost = null;

  function clearFlipGhost() {
    if (!activeGhost) return;
    for (const el of activeGhost) el.remove();
    activeGhost = null;
  }

  function animateDetailOpen(sourceRect) {
    clearFlipGhost();
    if (reducedMotion.matches) { lastDetailRect = imageFrame.getBoundingClientRect(); return; }
    for (const anim of imageFrame.getAnimations()) anim.cancel();
    for (const anim of detailVeil.getAnimations()) anim.cancel();
    for (const anim of outline.getAnimations()) anim.cancel();
    for (const anim of bar.getAnimations()) anim.cancel();
    const targetRect = imageFrame.getBoundingClientRect();
    lastDetailRect = targetRect;
    detailVeil.animate([{opacity:0}, {opacity:1}], {duration:200, easing:EASE_OUT});
    outline.animate([
      {opacity:0, transform:'translate3d(-10px, 0, 0)'},
      {opacity:1, transform:'translate3d(0, 0, 0)'},
    ], {duration:240, easing:EASE_OUT});
    bar.animate([{opacity:0}, {opacity:1}], {duration:200, easing:EASE_OUT});
    if (sourceRect && sourceRect.width > 0 && sourceRect.height > 0 && targetRect.width > 0 && targetRect.height > 0) {
      const dx = (sourceRect.left + sourceRect.width / 2) - (targetRect.left + targetRect.width / 2);
      const dy = (sourceRect.top + sourceRect.height / 2) - (targetRect.top + targetRect.height / 2);
      const sx = clamp(sourceRect.width / targetRect.width, 0.12, 2);
      const sy = clamp(sourceRect.height / targetRect.height, 0.12, 2);
      detailFlipActive = true;
      const anim = imageFrame.animate([
        {transform:`translate3d(${dx}px, ${dy}px, 0) scale(${sx}, ${sy})`, opacity:0.94},
        {transform:'translate3d(0, 0, 0) scale(1, 1)', opacity:1},
      ], {duration:300, easing:SPRING_SNAPPY});
      const done = () => { detailFlipActive = false; updateDetailScale(); };
      anim.onfinish = done;
      anim.oncancel = done;
    } else {
      imageFrame.animate([
        {transform:'scale(0.96)', opacity:0},
        {transform:'scale(1)', opacity:1},
      ], {duration:240, easing:SPRING_SNAPPY});
    }
  }

  function animateDetailClose(node, fromRect, imgSrc, platform, borderRadius) {
    clearFlipGhost();
    if (reducedMotion.matches || !fromRect || !fromRect.width || !fromRect.height || !imgSrc) return;
    const dest = node ? triggerFor(node) : null;
    const destRect = dest?.isConnected ? dest.getBoundingClientRect() : null;
    const visibleOnCanvas = Boolean(destRect && destRect.width > 0 && destRect.height > 0 &&
      destRect.right > vpLeft && destRect.left < vpLeft + vpWidth && destRect.bottom > vpTop && destRect.top < vpTop + vpHeight);
    const veil = make('div', {class:'flip-veil', 'aria-hidden':'true'});
    const ghost = make('div', {class:'flip-ghost smooth-corners', 'data-platform':platform || 'desktop-web', 'aria-hidden':'true'}, make('img', {src:imgSrc, alt:''}));
    Object.assign(ghost.style, {
      left:`${fromRect.left}px`, top:`${fromRect.top}px`, width:`${fromRect.width}px`, height:`${fromRect.height}px`,
      borderRadius:borderRadius || '',
    });
    overlayHost.append(veil, ghost);
    activeGhost = [veil, ghost];
    veil.animate([{opacity:1}, {opacity:0}], {duration:200, easing:EASE_OUT, fill:'forwards'});
    let keyframes;
    if (visibleOnCanvas) {
      const dx = (destRect.left + destRect.width / 2) - (fromRect.left + fromRect.width / 2);
      const dy = (destRect.top + destRect.height / 2) - (fromRect.top + fromRect.height / 2);
      const sx = clamp(destRect.width / fromRect.width, 0.12, 2);
      const sy = clamp(destRect.height / fromRect.height, 0.12, 2);
      keyframes = [
        {transform:'translate3d(0, 0, 0) scale(1, 1)', opacity:1},
        {transform:`translate3d(${dx}px, ${dy}px, 0) scale(${sx}, ${sy})`, opacity:0.08},
      ];
    } else {
      keyframes = [
        {transform:'scale(1)', opacity:1},
        {transform:'scale(0.94)', opacity:0},
      ];
    }
    const anim = ghost.animate(keyframes, {duration:250, easing:EASE_OUT, fill:'forwards'});
    const cleanup = () => {
      if (activeGhost?.[1] === ghost) activeGhost = null;
      veil.remove(); ghost.remove();
    };
    anim.onfinish = cleanup;
    anim.oncancel = cleanup;
  }

  // ---------------------------------------------------------------------------
  // Camera Commit, Physics Step & Geodesic Flight
  // ---------------------------------------------------------------------------
  // Single-property GPU commit; snaps to device pixel grid only at rest.
  function commitCamera(snap = false) {
    let x = cam.x, y = cam.y;
    if (snap) {
      const dpr = window.devicePixelRatio || 1;
      x = Math.round(x * dpr) / dpr;
      y = Math.round(y * dpr) / dpr;
    }
    canvas.style.transform = `matrix(${cam.scale},0,0,${cam.scale},${x},${y})`;
    const pct = `${Math.round(cam.scale * 100)}%`;
    if (pct !== lastZoomText) { zoomValue.textContent = pct; lastZoomText = pct; }
    const outDisabled = cam.scale <= MIN_SCALE + 1e-4;
    const inDisabled = cam.scale >= MAX_SCALE - 1e-4;
    if (outDisabled !== lastZoomOutDisabled) { zoomOut.disabled = outDisabled; lastZoomOutDisabled = outDisabled; }
    if (inDisabled !== lastZoomInDisabled) { zoomIn.disabled = inDisabled; lastZoomInDisabled = inDisabled; }
    drawMinimap();
  }

  // ---------------------------------------------------------------------------
  // High-DPI Interactive Spatial Minimap (Toggle with M)
  // ---------------------------------------------------------------------------
  const minimapCtx = minimapCanvas.getContext('2d');
  let minimapUserHidden = false;
  let minimapScrub = null;
  let minimapGeom = {scale:1, ox:0, oy:0, w:160, h:100};

  function updateMinimapVisibility() {
    const fitsAll = view.width * cam.scale <= vpWidth + 4 && view.height * cam.scale <= vpHeight + 4;
    minimap.classList.toggle('is-hidden', minimapUserHidden || fitsAll);
  }

  function drawMinimap() {
    if (!minimapCtx || !view) return;
    updateMinimapVisibility();
    if (minimap.classList.contains('is-hidden')) return;
    const cssW = minimapCanvas.clientWidth || 160;
    const cssH = minimapCanvas.clientHeight || 100;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const pw = Math.round(cssW * dpr), ph = Math.round(cssH * dpr);
    if (minimapCanvas.width !== pw || minimapCanvas.height !== ph) {
      minimapCanvas.width = pw; minimapCanvas.height = ph;
    }
    const pad = 6;
    const s = Math.min((cssW - pad * 2) / Math.max(1, view.width), (cssH - pad * 2) / Math.max(1, view.height));
    const ox = (cssW - view.width * s) / 2;
    const oy = (cssH - view.height * s) / 2;
    minimapGeom = {scale:s, ox, oy, w:cssW, h:cssH};

    minimapCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
    minimapCtx.clearRect(0, 0, cssW, cssH);
    const dark = theme === 'dark';
    // Subtle expanded branch frames footprint.
    for (const rect of branchRegionRects.values()) {
      minimapCtx.fillStyle = dark ? 'rgba(255,255,255,0.035)' : 'rgba(0,0,0,0.025)';
      minimapCtx.strokeStyle = dark ? 'rgba(255,255,255,0.10)' : 'rgba(0,0,0,0.07)';
      minimapCtx.lineWidth = 0.75;
      minimapCtx.beginPath();
      minimapCtx.roundRect(ox + rect.x * s, oy + rect.y * s, Math.max(4, rect.width * s), Math.max(4, rect.height * s), 3);
      minimapCtx.fill();
      minimapCtx.stroke();
    }
    // Delicate flow edges footprint.
    minimapCtx.strokeStyle = dark ? 'rgba(255,255,255,0.12)' : 'rgba(0,0,0,0.08)';
    minimapCtx.lineWidth = 0.75;
    minimapCtx.beginPath();
    for (const edge of view.edges) {
      if (!edge.points?.length) continue;
      minimapCtx.moveTo(ox + edge.points[0][0] * s, oy + edge.points[0][1] * s);
      for (let i = 1; i < edge.points.length; i++) minimapCtx.lineTo(ox + edge.points[i][0] * s, oy + edge.points[i][1] * s);
    }
    minimapCtx.stroke();
    // Airy neutral nodes footprint.
    for (const node of view.nodes) {
      const rp = renderedPos.get(node.id);
      const nx = rp ? rp.x : node.x;
      const ny = rp ? rp.y : node.y;
      const nw = (rp ? rp.width : (node.width || 160)) * s;
      let nh = rp ? rp.height * s : ((node.kind === 'screen' ? (node.width || 160) * 0.65 : 68) * s);
      if (!rp && node.kind === 'screen') {
        const sc = data.screens[node.screen];
        const v = sc && variantFor(sc);
        if (v?.width && v?.height) nh = nw * (v.height / v.width);
      }
      minimapCtx.fillStyle = node.kind === 'screen'
        ? (dark ? 'rgba(255,255,255,0.16)' : 'rgba(0,0,0,0.11)')
        : (dark ? 'rgba(255,255,255,0.08)' : 'rgba(0,0,0,0.06)');
      minimapCtx.beginPath();
      minimapCtx.roundRect(ox + nx * s, oy + ny * s, Math.max(2, nw), Math.max(2, nh), 2);
      minimapCtx.fill();
    }
    // Crisp, low-contrast hairline viewport reticle.
    const vx = Math.round((-cam.x / cam.scale) * s + ox) + 0.5;
    const vy = Math.round((-cam.y / cam.scale) * s + oy) + 0.5;
    const vw = Math.max(6, Math.round((vpWidth / cam.scale) * s));
    const vh = Math.max(6, Math.round((vpHeight / cam.scale) * s));
    minimapCtx.fillStyle = dark ? 'rgba(255,255,255,0.05)' : 'rgba(0,0,0,0.03)';
    minimapCtx.strokeStyle = dark ? 'rgba(255,255,255,0.24)' : 'rgba(0,0,0,0.18)';
    minimapCtx.lineWidth = 0.75;
    minimapCtx.beginPath();
    minimapCtx.roundRect(vx, vy, vw, vh, 3.5);
    minimapCtx.fill();
    minimapCtx.stroke();
  }

  function panToMinimapPoint(clientX, clientY, animate = false) {
    const rect = minimapCanvas.getBoundingClientRect();
    const mx = clientX - rect.left;
    const my = clientY - rect.top;
    const wx = (mx - minimapGeom.ox) / minimapGeom.scale;
    const wy = (my - minimapGeom.oy) / minimapGeom.scale;
    fitting = false;
    const b = cameraBounds(cam.scale);
    const tx = clamp(vpWidth / 2 - wx * cam.scale, b.minX, b.maxX);
    const ty = clamp(vpHeight / 2 - wy * cam.scale, b.minY, b.maxY);
    if (animate) flyTo(tx, ty, cam.scale, {animate:true});
    else { stopMotion(); cam.x = tx; cam.y = ty; commitCamera(false); }
  }

  minimap.addEventListener('pointerdown', event => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    minimapScrub = event.pointerId;
    try { minimap.setPointerCapture(event.pointerId); } catch {}
    panToMinimapPoint(event.clientX, event.clientY, false);
  });
  minimap.addEventListener('pointermove', event => {
    if (minimapScrub !== event.pointerId) return;
    if (event.pointerType === 'mouse' && !(event.buttons & 1)) { minimapScrub = null; return; }
    event.preventDefault();
    panToMinimapPoint(event.clientX, event.clientY, false);
  });
  const endMinimapScrub = event => {
    if (minimapScrub !== event.pointerId) return;
    minimapScrub = null;
    if (minimap.hasPointerCapture(event.pointerId)) { try { minimap.releasePointerCapture(event.pointerId); } catch {} }
    commitCamera(true);
  };
  minimap.addEventListener('pointerup', endMinimapScrub);
  minimap.addEventListener('pointercancel', endMinimapScrub);
  minimap.addEventListener('lostpointercapture', endMinimapScrub);

  // ---------------------------------------------------------------------------
  // Spatial Quick-Jump Command Palette (Cmd/Ctrl+K or /)
  // ---------------------------------------------------------------------------
  const paletteInput = make('input', {class:'palette-input', type:'text', placeholder:'Jump to screen, branch, or action…', 'aria-label':'Search journey nodes and actions', autocomplete:'off', spellcheck:'false'});
  const paletteList = make('ul', {class:'palette-list', role:'listbox'});
  const paletteCard = make('div', {class:'palette-card'},
    make('div', {class:'palette-input-row'}, paletteInput, make('span', {class:'palette-hint', 'aria-hidden':'true'}, 'ESC')),
    paletteList);
  const paletteOverlay = make('div', {class:'palette-backdrop', role:'dialog', 'aria-modal':'true', 'aria-label':'Quick jump palette', hidden:'true'}, paletteCard);
  overlayHost.append(paletteOverlay);

  let paletteOpen = false, paletteMatches = [], paletteIndex = 0, paletteReturnFocus = null;
  const extraActions = Array.isArray(options.actions) ? [...options.actions] : [];

  function paletteEntries() {
    const entries = [];
    const mainNodes = data.graph.nodes;
    for (const node of mainNodes) {
      entries.push({kind:node.kind, label:node.title, meta:node.kind === 'screen' ? 'Screen' : node.kind === 'decision' ? 'Decision' : 'Step', node});
    }
    for (const branch of (data.branches || [])) {
      for (const node of branch.nodes) {
        entries.push({kind:node.kind, label:node.title, meta:branch.title, node, branch});
      }
    }
    entries.push(
      {kind:'action', label:'Fit to screen', meta:'0', run:() => fitCanvas({animate:true})},
      {kind:'action', label:'Reset zoom to 100%', meta:'1', run:() => { syncViewportMetrics(); fitting = false; const wx = (vpWidth / 2 - cam.x) / cam.scale, wy = (vpHeight / 2 - cam.y) / cam.scale; flyTo(vpWidth / 2 - wx, vpHeight / 2 - wy, 1, {animate:true}); }},
      {kind:'action', label:`Switch to ${theme === 'light' ? 'Dark' : 'Light'} mode`, meta:'Theme', run:() => setTheme(theme === 'light' ? 'dark' : 'light', {animate:true})},
      {kind:'action', label:`${minimapUserHidden ? 'Show' : 'Hide'} minimap`, meta:'M', run:() => { minimapUserHidden = !minimapUserHidden; drawMinimap(); }},
    );
    if (installButton) entries.push({kind:'action', label:'Copy install command', meta:'CLI', run:() => installButton.click()});
    for (const action of extraActions) {
      if (action && typeof action.label === 'string' && typeof action.run === 'function') {
        entries.push({kind:'action', label:action.label, meta:typeof action.meta === 'string' ? action.meta : '', run:action.run});
      }
    }
    return entries;
  }

  function fuzzyScore(query, text) {
    if (!query) return 1;
    const q = query.toLowerCase(), t = text.toLowerCase();
    const idx = t.indexOf(q);
    if (idx !== -1) return 100 - idx;
    let qi = 0, score = 0;
    for (let ti = 0; ti < t.length && qi < q.length; ti++) {
      if (t[ti] === q[qi]) { qi++; score += 2; }
    }
    return qi === q.length ? score : 0;
  }

  function renderPalette() {
    const q = paletteInput.value.trim();
    paletteMatches = paletteEntries()
      .map(item => ({item, score:Math.max(fuzzyScore(q, item.label), fuzzyScore(q, item.meta) * 0.6)}))
      .filter(entry => entry.score > 0)
      .sort((a, b) => b.score - a.score)
      .slice(0, 12)
      .map(entry => entry.item);
    paletteIndex = clamp(paletteIndex, 0, Math.max(0, paletteMatches.length - 1));
    if (!paletteMatches.length) {
      paletteList.replaceChildren(make('li', {class:'palette-empty'}, 'No matching nodes or actions'));
      return;
    }
    paletteList.replaceChildren(...paletteMatches.map((item, i) => {
      const btn = make('button', {class:'palette-item', type:'button', role:'option', 'aria-selected':String(i === paletteIndex), onMouseenter:() => { paletteIndex = i; updatePaletteSelection(); }, onClick:event => executePaletteItem(item, event.shiftKey)},
        make('span', {}, item.label), make('span', {class:'palette-meta'}, item.meta));
      return make('li', {}, btn);
    }));
  }

  function updatePaletteSelection() {
    const buttons = paletteList.querySelectorAll('.palette-item');
    buttons.forEach((btn, i) => btn.setAttribute('aria-selected', String(i === paletteIndex)));
    buttons[paletteIndex]?.scrollIntoView?.({block:'nearest'});
  }

  function openPalette() {
    if (paletteOpen || dialog.open) return;
    paletteReturnFocus = getActiveElement();
    paletteOpen = true;
    paletteInput.value = '';
    paletteIndex = 0;
    paletteOverlay.hidden = false;
    renderPalette();
    paletteInput.focus();
    if (!reducedMotion.matches) {
      paletteOverlay.animate([{opacity:0}, {opacity:1}], {duration:160, easing:EASE_OUT});
      paletteCard.animate([
        {opacity:0, transform:'translate3d(0, -8px, 0) scale(0.97)'},
        {opacity:1, transform:'translate3d(0, 0, 0) scale(1)'},
      ], {duration:220, easing:SPRING_SNAPPY});
    }
  }

  function closePalette({restoreFocus = true} = {}) {
    if (!paletteOpen) return;
    paletteOpen = false;
    paletteOverlay.hidden = true;
    if (restoreFocus && paletteReturnFocus?.isConnected) paletteReturnFocus.focus({preventScroll:true});
    paletteReturnFocus = null;
  }

  function executePaletteItem(item, openDetailDirect = false) {
    closePalette({restoreFocus:false});
    if (item.run) { item.run(); viewport.focus({preventScroll:true}); return; }
    const target = resolveNode(item.node.id);
    if (!target) return;
    if (openDetailDirect && target.kind === 'screen') { openScreen(target); return; }
    locateNode(target, {animate:true});
    nodeEls.get(target.id)?.focus({preventScroll:true});
  }

  paletteOverlay.addEventListener('click', event => { if (event.target === paletteOverlay) closePalette(); });
  paletteInput.addEventListener('input', () => { paletteIndex = 0; renderPalette(); });
  paletteInput.addEventListener('keydown', event => {
    if (event.key === 'Escape') { event.preventDefault(); closePalette(); return; }
    if (event.key === 'ArrowDown') { event.preventDefault(); if (paletteMatches.length) { paletteIndex = (paletteIndex + 1) % paletteMatches.length; updatePaletteSelection(); } return; }
    if (event.key === 'ArrowUp') { event.preventDefault(); if (paletteMatches.length) { paletteIndex = (paletteIndex - 1 + paletteMatches.length) % paletteMatches.length; updatePaletteSelection(); } return; }
    if (event.key === 'Enter' && paletteMatches[paletteIndex]) { event.preventDefault(); executePaletteItem(paletteMatches[paletteIndex], event.shiftKey); }
  });

  // ---------------------------------------------------------------------------
  // Viewport-Prioritized Opposite-Theme Warmup & Retained Decode Cache
  // ---------------------------------------------------------------------------
  // Retains decoded HTMLImageElement / ImageBitmap refs in a bounded LRU map so Blink/WebKit never evict warm textures.
  const MAX_DECODE_CACHE = 64;
  const decodedCache = new Map();
  let warmTimer = 0;
  let warmTaskController = null;
  let warmRunId = 0;

  function isNodeInViewport(node, margin = 120) {
    if (!node) return false;
    const rp = renderedPos.get(node.id);
    const nx = rp ? rp.x : node.x;
    const ny = rp ? rp.y : node.y;
    const w = rp ? rp.width : (node.width || 160);
    const sc = node.kind === 'screen' ? data.screens[node.screen] : null;
    const v = sc && variantFor(sc);
    const h = rp ? rp.height : (v?.width && v?.height ? w * (v.height / v.width) + 60 : 280);
    const sx0 = nx * cam.scale + cam.x;
    const sy0 = ny * cam.scale + cam.y;
    const sx1 = (nx + w) * cam.scale + cam.x;
    const sy1 = (ny + h) * cam.scale + cam.y;
    const vw = vpWidth || window.innerWidth || 1200;
    const vh = vpHeight || window.innerHeight || 800;
    return sx1 >= -margin && sx0 <= vw + margin && sy1 >= -margin && sy0 <= vh + margin;
  }

  function distanceToViewportCenter(node) {
    const rp = renderedPos.get(node.id);
    const nx0 = rp ? rp.x : node.x;
    const ny0 = rp ? rp.y : node.y;
    const nw = rp ? rp.width : (node.width || 160);
    const nh = rp ? rp.height : 280;
    const vw = vpWidth || window.innerWidth || 1200;
    const vh = vpHeight || window.innerHeight || 800;
    const wcx = (vw / 2 - cam.x) / Math.max(0.05, cam.scale);
    const wcy = (vh / 2 - cam.y) / Math.max(0.05, cam.scale);
    const nx = nx0 + nw / 2;
    const ny = ny0 + nh / 2;
    return Math.hypot(nx - wcx, ny - wcy);
  }

  function retainDecoded(url, entry) {
    if (decodedCache.has(url)) decodedCache.delete(url);
    decodedCache.set(url, entry);
    if (decodedCache.size > MAX_DECODE_CACHE) {
      const oldestKey = decodedCache.keys().next().value;
      const oldest = decodedCache.get(oldestKey);
      oldest?.bitmap?.close?.();
      decodedCache.delete(oldestKey);
    }
  }

  function warmUrlToCache(url, priority = 'low') {
    if (!url) return Promise.resolve();
    const existing = decodedCache.get(url);
    if (existing) return existing.promise;
    const img = new Image();
    img.decoding = 'async';
    if ('fetchPriority' in img) img.fetchPriority = priority;
    img.src = url;
    const promise = decodeImage(img).then(() => {
      // Optional off-main-thread GPU bitmap retention when available (keeps detail/branch switches instant).
      if (typeof createImageBitmap === 'function' && img.naturalWidth > 0) {
        return createImageBitmap(img).then(bitmap => {
          const rec = decodedCache.get(url);
          if (rec) rec.bitmap = bitmap;
          else bitmap.close?.();
        }).catch(() => {});
      }
    });
    retainDecoded(url, {img, bitmap: null, promise});
    return promise;
  }

  function warmBindingStandby(binding, targetTheme, priority = 'low') {
    if (!binding?.button?.isConnected || binding.failed) return Promise.resolve();
    const existing = binding.layers[targetTheme];
    if (existing?.isConnected && existing.complete && existing.naturalWidth > 0) return Promise.resolve();
    const img = createLayerImage(binding, targetTheme, {priority, standby: targetTheme !== theme});
    return decodeImage(img).then(() => {
      if (signal.aborted || !binding.button.isConnected || binding.failed) return;
      if (!img.isConnected && img.naturalWidth > 0) {
        // Attach only after decode completes so DOM never carries half-loaded standby images.
        binding.button.append(img);
      }
    });
  }

  function prefetchDetailNeighbors(index) {
    const alt = theme === 'light' ? 'dark' : 'light';
    for (const offset of [0, 1, -1, 2]) {
      const entry = sequence[index + offset];
      if (!entry) continue;
      const screen = data.screens[entry.node.screen];
      if (!screen) continue;
      if (offset !== 0) warmUrlToCache(variantFor(screen, theme).src, 'low');
      warmUrlToCache(variantFor(screen, alt).src, 'low');
    }
  }

  function runPostTask(fn, taskSignal) {
    if (typeof window.scheduler?.postTask === 'function') {
      return window.scheduler.postTask(fn, taskSignal ? {signal: taskSignal} : {priority: 'background'}).catch(() => {});
    }
    return new Promise(resolve => {
      const sched = window.requestIdleCallback || (cb => setTimeout(cb, 16));
      sched(() => {
        if (!taskSignal?.aborted) Promise.resolve(fn()).finally(resolve);
        else resolve();
      });
    });
  }

  function cancelWarmup() {
    clearTimeout(warmTimer);
    warmTimer = 0;
    warmRunId++;
    try { warmTaskController?.abort(); } catch {}
    warmTaskController = null;
  }

  function scheduleOppositeThemeWarmup(delayMs = 200) {
    if (signal.aborted || !initialLoadSettled) return;
    cancelWarmup();
    warmTimer = setTimeout(() => {
      warmTimer = 0;
      if (signal.aborted) return;
      startOppositeThemeWarmup('background');
    }, Math.min(delayMs, 600));
  }

  function startOppositeThemeWarmup(initialPriority = 'background') {
    const runId = ++warmRunId;
    const alt = theme === 'light' ? 'dark' : 'light';
    const hasTaskCtrl = typeof TaskController === 'function' && typeof window.scheduler?.postTask === 'function';
    warmTaskController = hasTaskCtrl ? new TaskController({priority: initialPriority}) : null;
    const taskSignal = warmTaskController?.signal;

    // Sort all mounted cards: currently visible in viewport first, then by distance to viewport center.
    const ranked = imageBindings
      .filter(b => !b.layers[alt]?.isConnected)
      .map(b => ({binding: b, visible: isNodeInViewport(b.node, 160), dist: distanceToViewportCenter(b.node)}))
      .sort((a, b) => (a.visible === b.visible ? a.dist - b.dist : a.visible ? -1 : 1));

    let cursor = 0;
    const pump = () => {
      if (signal.aborted || runId !== warmRunId || taskSignal?.aborted) return;
      if (cursor >= ranked.length) return;
      const batch = ranked.slice(cursor, cursor + 3);
      cursor += batch.length;
      runPostTask(async () => {
        if (signal.aborted || runId !== warmRunId) return;
        await Promise.all(batch.map(({binding, visible}) =>
          warmBindingStandby(binding, alt, visible ? 'high' : 'low')));
        pump();
      }, taskSignal);
    };
    pump();
  }

  function escalateOppositeThemeWarmup() {
    if (signal.aborted) return;
    const alt = theme === 'light' ? 'dark' : 'light';
    // Dynamically promote in-flight scheduler task priority on hover/focus intent (Chrome 94+ / Firefox 142+).
    if (warmTaskController?.setPriority) {
      try { warmTaskController.setPriority('user-blocking'); } catch {}
    }
    // Immediately kick off high-priority decode for every visible card in the viewport.
    for (const binding of imageBindings) {
      if (isNodeInViewport(binding.node, 160)) {
        warmBindingStandby(binding, alt, 'high');
      }
    }
    if (detail.node) {
      warmUrlToCache(variantFor(data.screens[detail.node.screen], alt).src, 'high');
    }
  }

  let motion = null;
  let rafId = 0;
  let wheelSettleTimer = 0;

  function stopMotion() {
    motion = null;
    clearTimeout(wheelSettleTimer);
    wheelSettleTimer = 0;
  }

  function scheduleFrame() {
    if (rafId) return;
    rafId = requestAnimationFrame(onFrame);
  }

  function onFrame(now) {
    rafId = 0;
    if (motion) {
      stepMotion(now);
      commitCamera(!motion);
      if (motion) scheduleFrame();
    }
  }

  function stepMotion(now) {
    const m = motion;
    if (!m) return;
    if (m.mode === 'flyTo') {
      const elapsed = Math.max(0, now - m.start);
      const p = m.duration <= 0 ? 1 : Math.min(1, elapsed / m.duration);
      const t = p < 0.5 ? 4 * p * p * p : 1 - Math.pow(-2 * p + 2, 3) / 2;
      if (p >= 1) {
        cam.x = m.targetX; cam.y = m.targetY; cam.scale = m.targetScale;
        motion = null;
        return;
      }
      let cx, cy, w;
      if (m.pureZoom) {
        cx = m.ux0; cy = m.uy0;
        w = m.w0 * Math.exp(m.zoomDir * FLY_RHO * m.S * t);
      } else {
        const s = t * m.S;
        const rs = FLY_RHO * s + m.r0;
        const u = (m.w0 / (m.rho2 * m.d1)) * (m.coshr0 * Math.tanh(rs) - m.sinhr0);
        w = m.w0 * m.coshr0 / Math.cosh(rs);
        cx = m.ux0 + u * m.dx;
        cy = m.uy0 + u * m.dy;
      }
      cam.scale = clamp(m.vpW / w, MIN_SCALE, MAX_SCALE);
      cam.x = m.vpW / 2 - cx * cam.scale;
      cam.y = m.vpH / 2 - cy * cam.scale;
      return;
    }

    const dt = clamp(now - m.last, 1, 32);
    m.last = now;

    if (m.mode === 'inertia') {
      const b = cameraBounds(cam.scale);
      const outX = cam.x < b.minX || cam.x > b.maxX;
      const outY = cam.y < b.minY || cam.y > b.maxY;
      const decay = Math.pow(DECEL, dt);
      const factor = (decay - 1) / LN_DECEL;
      const prevX = cam.x, prevY = cam.y;
      if (outX) {
        [cam.x, m.vx] = stepSpring(cam.x, m.vx, clamp(cam.x, b.minX, b.maxX), BOUND_OMEGA, dt);
      } else {
        cam.x += m.vx * factor;
        m.vx *= decay;
      }
      if (outY) {
        [cam.y, m.vy] = stepSpring(cam.y, m.vy, clamp(cam.y, b.minY, b.maxY), BOUND_OMEGA, dt);
      } else {
        cam.y += m.vy * factor;
        m.vy *= decay;
      }
      m.traveled = (m.traveled || 0) + Math.hypot(cam.x - prevX, cam.y - prevY);
      const errX = Math.abs(cam.x - clamp(cam.x, b.minX, b.maxX));
      const errY = Math.abs(cam.y - clamp(cam.y, b.minY, b.maxY));
      if (errX < 0.05 && errY < 0.05 && Math.hypot(m.vx, m.vy) < 0.005) {
        cam.x = clamp(cam.x, b.minX, b.maxX);
        cam.y = clamp(cam.y, b.minY, b.maxY);
        motion = null;
      }
      return;
    }

    if (m.mode === 'spring') {
      if (m.lockAnchor) {
        const logS = Math.log(cam.scale);
        const [nextLog, nextV] = stepSpring(logS, m.vLogScale, m.targetLogScale, m.omega, dt);
        m.vLogScale = nextV;
        cam.scale = clamp(Math.exp(nextLog), MIN_SCALE, MAX_SCALE);
        cam.x = m.anchorSX - m.anchorWX * cam.scale;
        cam.y = m.anchorSY - m.anchorWY * cam.scale;
        if (Math.abs(nextLog - m.targetLogScale) < 0.0004 && Math.abs(nextV) < 0.00005) {
          cam.scale = clamp(Math.exp(m.targetLogScale), MIN_SCALE, MAX_SCALE);
          cam.x = m.anchorSX - m.anchorWX * cam.scale;
          cam.y = m.anchorSY - m.anchorWY * cam.scale;
          motion = null;
          settleBoundsIfNeeded();
        }
        return;
      }
      const [nextX, nextVx] = stepSpring(cam.x, m.vx, m.targetX, m.omega, dt);
      const [nextY, nextVy] = stepSpring(cam.y, m.vy, m.targetY, m.omega, dt);
      cam.x = nextX; m.vx = nextVx;
      cam.y = nextY; m.vy = nextVy;
      if (Math.hypot(cam.x - m.targetX, cam.y - m.targetY) < 0.08 && Math.hypot(m.vx, m.vy) < 0.005) {
        cam.x = m.targetX; cam.y = m.targetY;
        motion = null;
      }
    }
  }

  function isOutOfBounds() {
    const b = cameraBounds(cam.scale);
    return cam.x < b.minX - 0.5 || cam.x > b.maxX + 0.5 || cam.y < b.minY - 0.5 || cam.y > b.maxY + 0.5;
  }

  function settleBoundsIfNeeded(vx = 0, vy = 0) {
    if (!isOutOfBounds()) return;
    if (reducedMotion.matches) {
      const b = cameraBounds(cam.scale);
      cam.x = clamp(cam.x, b.minX, b.maxX);
      cam.y = clamp(cam.y, b.minY, b.maxY);
      commitCamera(true);
      return;
    }
    motion = {mode:'inertia', vx, vy, last:performance.now()};
    scheduleFrame();
  }

  function startInertia(vx, vy) {
    if (reducedMotion.matches) {
      settleBoundsIfNeeded();
      return;
    }
    if (!isOutOfBounds() && Math.hypot(vx, vy) < FLING_MIN_SPEED) return;
    motion = {mode:'inertia', vx, vy, last:performance.now()};
    scheduleFrame();
  }

  // van Wijk & Nuij (2003) "Smooth and Efficient Zooming and Panning" geodesic flight.
  function flyTo(targetX, targetY, targetScale, {animate = true} = {}) {
    syncViewportMetrics();
    stopMotion();
    const s1 = clamp(targetScale, MIN_SCALE, MAX_SCALE);
    const sameSpot = Math.hypot(targetX - cam.x, targetY - cam.y) < 0.5 && Math.abs(s1 - cam.scale) < 0.0005;
    if (!animate || reducedMotion.matches || sameSpot || vpWidth <= 0 || vpHeight <= 0) {
      cam.x = targetX; cam.y = targetY; cam.scale = s1;
      commitCamera(true);
      return;
    }
    const vpW = vpWidth, vpH = vpHeight;
    const ux0 = (vpW / 2 - cam.x) / cam.scale;
    const uy0 = (vpH / 2 - cam.y) / cam.scale;
    const w0 = vpW / cam.scale;
    const ux1 = (vpW / 2 - targetX) / s1;
    const uy1 = (vpH / 2 - targetY) / s1;
    const w1 = vpW / s1;
    const dx = ux1 - ux0, dy = uy1 - uy0;
    const d2 = dx * dx + dy * dy;
    const d1 = Math.sqrt(d2);
    const rho2 = FLY_RHO * FLY_RHO;
    const rho4 = rho2 * rho2;
    let plan;
    if (d1 < 1e-3) {
      const S = Math.abs(Math.log(w1 / w0)) / FLY_RHO;
      plan = {
        mode:'flyTo', pureZoom:true, ux0, uy0, w0, S, zoomDir:w1 < w0 ? -1 : 1,
        vpW, vpH, targetX, targetY, targetScale:s1,
        start:performance.now(), duration:clamp(S * 240, 200, 420),
      };
    } else {
      const b0 = (w1 * w1 - w0 * w0 + rho4 * d2) / (2 * w0 * rho2 * d1);
      const b1 = (w1 * w1 - w0 * w0 - rho4 * d2) / (2 * w1 * rho2 * d1);
      const r0 = Math.asinh(-b0);
      const r1 = Math.asinh(-b1);
      const S = Math.abs(r1 - r0) / FLY_RHO;
      plan = {
        mode:'flyTo', pureZoom:false, ux0, uy0, w0, dx, dy, d1, rho2,
        r0, coshr0:Math.cosh(r0), sinhr0:Math.sinh(r0), S,
        vpW, vpH, targetX, targetY, targetScale:s1,
        start:performance.now(), duration:clamp(S * 260, 240, 520),
      };
    }
    motion = plan;
    scheduleFrame();
  }

  function springPanBy(dx, dy) {
    fitting = false;
    const b = cameraBounds(cam.scale);
    const baseTargetX = motion?.mode === 'spring' && !motion.lockAnchor ? motion.targetX : cam.x;
    const baseTargetY = motion?.mode === 'spring' && !motion.lockAnchor ? motion.targetY : cam.y;
    const targetX = clamp(baseTargetX + dx, b.minX, b.maxX);
    const targetY = clamp(baseTargetY + dy, b.minY, b.maxY);
    if (reducedMotion.matches) {
      stopMotion();
      cam.x = targetX; cam.y = targetY;
      commitCamera(true);
      return;
    }
    const vx = motion?.mode === 'spring' && !motion.lockAnchor ? motion.vx : 0;
    const vy = motion?.mode === 'spring' && !motion.lockAnchor ? motion.vy : 0;
    motion = {mode:'spring', lockAnchor:false, targetX, targetY, vx, vy, omega:PAN_OMEGA, last:performance.now()};
    scheduleFrame();
  }

  function zoomAroundSpring(nextScale, screenX, screenY) {
    fitting = false;
    const clamped = clamp(nextScale, MIN_SCALE, MAX_SCALE);
    const sx = clamp(screenX, 0, vpWidth);
    const sy = clamp(screenY, 0, vpHeight);
    const anchorWX = (sx - cam.x) / cam.scale;
    const anchorWY = (sy - cam.y) / cam.scale;
    if (reducedMotion.matches) {
      stopMotion();
      cam.scale = clamped;
      cam.x = sx - anchorWX * cam.scale;
      cam.y = sy - anchorWY * cam.scale;
      commitCamera(true);
      return;
    }
    const vLogScale = motion?.mode === 'spring' && motion.lockAnchor ? motion.vLogScale : 0;
    motion = {
      mode:'spring', lockAnchor:true,
      targetLogScale:Math.log(clamped), vLogScale,
      anchorSX:sx, anchorSY:sy, anchorWX, anchorWY,
      omega:ZOOM_OMEGA, last:performance.now(),
    };
    scheduleFrame();
  }

  function zoomAroundImmediate(nextScale, screenX, screenY) {
    fitting = false;
    stopMotion();
    const sx = clamp(screenX, 0, vpWidth);
    const sy = clamp(screenY, 0, vpHeight);
    const anchorWX = (sx - cam.x) / cam.scale;
    const anchorWY = (sy - cam.y) / cam.scale;
    cam.scale = clamp(nextScale, MIN_SCALE, MAX_SCALE);
    cam.x = sx - anchorWX * cam.scale;
    cam.y = sy - anchorWY * cam.scale;
    commitCamera(false);
    scheduleWheelSettle();
  }

  function scheduleWheelSettle() {
    clearTimeout(wheelSettleTimer);
    wheelSettleTimer = setTimeout(() => {
      wheelSettleTimer = 0;
      if (pointers.size === 0 && !motion) {
        if (isOutOfBounds()) settleBoundsIfNeeded();
        else commitCamera(true);
      }
    }, 140);
  }

  function targetScaleForStep(direction) {
    const base = motion?.mode === 'spring' && motion.lockAnchor ? Math.exp(motion.targetLogScale) : cam.scale;
    let next = direction > 0 ? base * ZOOM_STEP : base / ZOOM_STEP;
    if (Math.abs(next - 1) < 0.06) next = 1;
    return clamp(next, MIN_SCALE, MAX_SCALE);
  }

  function fitMetrics() {
    syncViewportMetrics();
    const s = clamp(Math.min(1, (vpWidth - 24) / view.width, (vpHeight - 24) / view.height), MIN_SCALE, MAX_SCALE);
    return {
      scale: s,
      x: (vpWidth - view.width * s) / 2,
      y: Math.max(12, (vpHeight - view.height * s) / 2),
    };
  }

  function fitCanvas({animate = false} = {}) {
    fitting = true;
    const target = fitMetrics();
    flyTo(target.x, target.y, target.scale, {animate});
  }

  function focusBounds(bounds, {animate = true} = {}) {
    syncViewportMetrics();
    fitting = false;
    const s = clamp(Math.min(1, (vpWidth - 48) / bounds.width, (vpHeight - 48) / bounds.height), MIN_SCALE, MAX_SCALE);
    // A canvas that fits across stays centred whichever node is located.
    const across = view.width * s <= vpWidth;
    const x = across ? (vpWidth - view.width * s) / 2 : vpWidth / 2 - (bounds.x + bounds.width / 2) * s;
    const y = vpHeight / 2 - (bounds.y + bounds.height / 2) * s;
    flyTo(x, y, s, {animate});
  }

  // ---------------------------------------------------------------------------
  // Graph & Branch State
  // ---------------------------------------------------------------------------
  let freshlyExpandedBranch = null;
  let edgeBranchMap = new Map();
  let renderedEdgeRefs = [];
  let renderedRegionEls = new Map();
  let connectionsSvg = null;
  function rebuildView() {
    const branches = (data.branches || []).filter(branch => expanded.has(branch.id));
    edgeBranchMap = new Map();
    for (const branch of branches) {
      for (const edge of branch.edges) edgeBranchMap.set(edge, branch);
    }
    view = {...data.graph,
      width: Math.max(data.graph.width, ...branches.map(branch => branch.bounds.x + branch.bounds.width)),
      height: Math.max(data.graph.height, ...branches.map(branch => branch.bounds.y + branch.bounds.height)),
      nodes: [...data.graph.nodes, ...branches.flatMap(branch => branch.nodes)],
      edges: [...data.graph.edges, ...branches.flatMap(branch => branch.edges)]};
  }
  function toggleBranch(branch, show = !expanded.has(branch.id)) {
    // The branch takes over the view and focus, so the detail must not restore them.
    closeDetail({restore:false, animate:false});
    if (show) {
      returnViews.set(branch.id, {scale:cam.scale, x:cam.x, y:cam.y, fitting});
      expanded.add(branch.id);
      freshlyExpandedBranch = branch;
    } else expanded.delete(branch.id);
    rebuildView(); render();
    freshlyExpandedBranch = null;
    if (show) {
      const region = branchRegionRects.get(branch.id);
      const shiftY = region?.dy || 0;
      const box = region ? {
        x: Math.min(branch.bounds.x, region.x),
        y: Math.min(branch.bounds.y + shiftY, region.y),
        width: Math.max(branch.bounds.x + branch.bounds.width, region.x + region.width) - Math.min(branch.bounds.x, region.x),
        height: Math.max(branch.bounds.y + shiftY + branch.bounds.height, region.y + region.height) - Math.min(branch.bounds.y + shiftY, region.y),
      } : branch.bounds;
      focusBounds(box, {animate:true});
      nodeEls.get(branch.nodes[0].id)?.focus({preventScroll:true});
    } else {
      const origin = view.nodes.find(node => node.id === branch.from);
      const previous = returnViews.get(branch.id);
      if (previous) {
        fitting = previous.fitting;
        if (fitting) fitCanvas({animate:true});
        else flyTo(previous.x, previous.y, previous.scale, {animate:true});
        returnViews.delete(branch.id);
      } else focusBounds({x:origin.x - 40, y:origin.y - 40, width:640, height:600}, {animate:true});
      nodeEls.get(branch.from)?.querySelector('.branch-trigger')?.focus({preventScroll:true});
    }
  }
  function branchButton(branch) {
    return make('button', {class:'control branch-trigger', type:'button', 'aria-expanded':expanded.has(branch.id), onClick:() => toggleBranch(branch)}, branch.action, icon('chevron'));
  }

  // ---------------------------------------------------------------------------
  // Screenshot Detail Dialog & History Ownership
  // ---------------------------------------------------------------------------
  const detail = {node:null, trigger:null, view:null};
  const page = Math.random().toString(36).slice(2);
  let awaitingPop = false, queuedOpen = null, settleTimer;
  const detailURL = id => {
    const url = new URL(location.href);
    if (id) url.searchParams.set('detail', id); else url.searchParams.delete('detail');
    return url;
  };
  const triggerFor = node => nodeEls.get(node.id)?.querySelector('.screen-button') || null;
  function openScreen(node, trigger = triggerFor(node)) {
    if (!dialog.open) finishDetail({animate:false});
    if (syncUrl && awaitingPop) { queuedOpen = () => openScreen(node, trigger); return; }
    showDetail(node, trigger);
    if (syncUrl) history.pushState({...history.state, journeyDetail:node.id, journeyPage:page}, '', detailURL(node.id));
  }
  function closeDetail({restore = true, animate = true} = {}) {
    if (!dialog.open) return;
    if (imageFrame.offsetWidth) lastDetailRect = imageFrame.getBoundingClientRect();
    dialog.close();
    finishDetail({restore, animate});
  }
  function finishDetail({restore = true, animate = true} = {}) {
    const {node, trigger, view:covered} = detail;
    if (!node) return;
    const fromRect = lastDetailRect;
    const imgSrc = fullImage.currentSrc || fullImage.src;
    const platform = imageFrame.dataset.platform;
    const borderRadius = dialog.open ? getComputedStyle(imageFrame).borderTopLeftRadius : imageFrame.dataset.lastRadius;
    Object.assign(detail, {node:null, trigger:null, view:null});
    stopWheelMotion();
    resetDetailZoom();
    if (restore) {
      syncViewportMetrics();
      if (covered.scale === cam.scale && covered.width === vpWidth && covered.height === vpHeight) {
        stopMotion();
        cam.x = covered.x; cam.y = covered.y; cam.scale = covered.scale;
        commitCamera(true);
      }
      if (trigger?.isConnected) trigger.focus({preventScroll:true});
    }
    if (animate && restore) animateDetailClose(node, fromRect, imgSrc, platform, borderRadius);
    if (!syncUrl) return;
    if (!new URLSearchParams(location.search).has('detail')) return;
    if (history.state?.journeyDetail === node.id && history.state.journeyPage === page) {
      awaitingPop = true;
      history.back();
      settleTimer = setTimeout(settleHistory, 1000);
    } else history.replaceState(history.state, '', detailURL(null));
  }
  function settleHistory() {
    awaitingPop = false; clearTimeout(settleTimer);
    const next = queuedOpen;
    queuedOpen = null;
    next?.();
  }
  dialog.addEventListener('close', () => { if (!dialog.open) finishDetail(); });
  function showDetail(node, trigger, {fromWheel = false, direction = 0, animate = true} = {}) {
    const screen = data.screens[node.screen];
    const variant = variantFor(screen);
    const wasOpen = dialog.open;
    const sourceRect = !wasOpen && trigger?.isConnected ? trigger.getBoundingClientRect() : null;
    cancelGesture();
    stopMotion();
    clearFlipGhost();
    if (!wasOpen) {
      syncViewportMetrics();
      Object.assign(detail, {trigger, origin:node.id, view:{scale:cam.scale, x:cam.x, y:cam.y, width:vpWidth, height:vpHeight}});
    }
    detail.node = node;
    resetDetailZoom();
    dialogTitle.textContent = node.title;
    dialogStatus.textContent = [node.state, screen.historical ? screen.versionLabel : null].filter(Boolean).join(' · ');
    for (const [id, entry] of outlineItems) {
      if (id === node.id) entry.firstChild.setAttribute('aria-current', 'step'); else entry.firstChild.removeAttribute('aria-current');
    }
    caption.replaceChildren(...[make('strong', {}, node.title), dialogStatus.textContent ? make('span', {}, dialogStatus.textContent) : null].filter(Boolean));
    const index = sequence.findIndex(entry => entry.node.id === node.id);
    prefetchDetailNeighbors(index);
    // A step button that disables itself while focused hands focus to its partner.
    const stepped = getActiveElement();
    previous.disabled = index <= 0; next.disabled = index < 0 || index === sequence.length - 1;
    if (stepped?.disabled) {
      const partner = stepped === previous ? next : previous;
      (partner.disabled ? outlineItems.get(node.id)?.firstChild : partner)?.focus();
    }
    imageFrame.dataset.platform = platformFor(screen);
    setLqip(imageFrame, variant);
    fullImage.width = variant.width; fullImage.height = variant.height;
    fullImage.src = variant.src; fullImage.alt = `${node.title} · ${node.state || screen.title}`;
    dialogActions.replaceChildren(...(data.branches || []).filter(branch => branch.from === node.id).map(branchButton));
    if (!wasOpen) {
      dialog.showModal();
      updateDetailScale();
      imageFrame.dataset.lastRadius = getComputedStyle(imageFrame).borderTopLeftRadius;
      const activeEntry = outlineItems.get(node.id);
      wheel.activeH = wheel.curActiveH = activeEntry?.offsetHeight || 22;
      springWheelTo(Math.max(0, index), {animate:false});
      if (animate) animateDetailOpen(sourceRect);
      else lastDetailRect = imageFrame.getBoundingClientRect();
      const current = activeEntry?.firstChild;
      if (current?.offsetParent) current.focus({preventScroll:true});
    } else {
      updateDetailScale();
      const activeEntry = outlineItems.get(node.id);
      wheel.activeH = activeEntry?.offsetHeight || 22;
      if (!fromWheel) springWheelTo(Math.max(0, index), {animate:true});
      else if (wheel.mode === 'idle') { wheel.curActiveH = wheel.activeH; renderWheel(); }
      const now = performance.now();
      const rapidScrub = now - wheel.lastSwitchAt < 110;
      wheel.lastSwitchAt = now;
      if (!reducedMotion.matches && !rapidScrub && direction !== 0) {
        for (const anim of fullImage.getAnimations()) anim.cancel();
        fullImage.animate([
          {transform:`translate3d(0, ${direction * 8}px, 0)`, opacity:0.6},
          {transform:'translate3d(0, 0, 0)', opacity:1},
        ], {duration:160, easing:EASE_OUT});
      }
    }
    if (detail.node) options.onSelectScreen?.(detail.node);
  }
  // Prev, Next and the rotary wheel move within the one detail history entry.
  function switchDetail(node, {fromWheel = false} = {}) {
    if (!dialog.open || detail.node?.id === node.id) return;
    const prevIdx = sequence.findIndex(entry => entry.node.id === detail.node?.id);
    const nextIdx = sequence.findIndex(entry => entry.node.id === node.id);
    const direction = nextIdx > prevIdx ? 1 : nextIdx < prevIdx ? -1 : 0;
    const branch = (data.branches || []).find(branch => !expanded.has(branch.id) && branch.nodes.some(item => item.id === node.id));
    if (branch) returnViews.set(branch.id, {...detail.view, fitting});
    const target = resolveNode(node.id);
    detail.trigger = triggerFor({id:detail.origin});
    showDetail(target, detail.trigger, {fromWheel, direction});
    if (syncUrl) {
      const state = history.state?.journeyPage === page ? {...history.state, journeyDetail:target.id} : history.state;
      history.replaceState(state, '', detailURL(target.id));
    }
  }

  // ---------------------------------------------------------------------------
  // Graph Rendering, Notes & History-Owned Links
  // ---------------------------------------------------------------------------
  function connectorPath(points) {
    let path = `M ${points[0].join(' ')}`;
    for (let i = 1; i < points.length - 1; i++) {
      const [x, y] = points[i];
      const [px, py] = points[i - 1], [nx, ny] = points[i + 1];
      const incoming = Math.hypot(x - px, y - py), outgoing = Math.hypot(nx - x, ny - y);
      const radius = Math.min(16, incoming / 2, outgoing / 2);
      if (!radius) continue;
      const entry = [x + (px - x) * radius / incoming, y + (py - y) * radius / incoming];
      const exit = [x + (nx - x) * radius / outgoing, y + (ny - y) * radius / outgoing];
      path += ` L ${entry.join(' ')} Q ${x} ${y} ${exit.join(' ')}`;
    }
    return `${path} L ${points.at(-1).join(' ')}`;
  }
  function syncGraphLayout() {
    if (!view) return;
    renderedPos.clear();
    for (const node of view.nodes) {
      const el = nodeEls.get(node.id);
      if (el) el.style.top = `${node.y}px`;
    }
    for (const node of view.nodes) {
      const el = nodeEls.get(node.id);
      const w = el?.offsetWidth || node.width || 160;
      const h = el?.offsetHeight || (node.kind === 'screen' ? 280 : 80);
      const frameEl = el?.querySelector('.screen-frame');
      const frameBottom = frameEl ? node.y + frameEl.offsetTop + frameEl.offsetHeight : node.y + h;
      const hasTriggers = Boolean(el?.querySelector('.branch-triggers'));
      renderedPos.set(node.id, {
        node,
        x: node.x,
        y: node.y,
        width: w,
        height: h,
        frameBottom,
        hasTriggers,
        isSpine: spineNodeIds.has(node.id),
      });
    }

    const activeBranches = (data.branches || []).filter(b => expanded.has(b.id));
    const nodeExtraY = new Map();
    const nodeBandMap = new Map();
    const branchBandsMap = new Map();
    for (const branch of activeBranches) {
      const bands = [];
      for (const node of [...branch.nodes].sort((a, b) => a.y - b.y)) {
        const rp = renderedPos.get(node.id);
        if (!rp) continue;
        const last = bands.at(-1);
        const rawBottom = rp.y + rp.height;
        const disjointX = last && last.items.every(it => rp.x >= it.x + it.width || rp.x + rp.width <= it.x);
        if (last && (Math.abs(node.y - last.rawY) <= 4 || (disjointX && node.y < last.rawBottom - 4))) {
          last.items.push(rp);
          last.rawBottom = Math.max(last.rawBottom, rawBottom);
        } else {
          bands.push({rawY:node.y, rawBottom, items:[rp]});
        }
      }
      let bandShift = 0;
      const bandInfos = [];
      for (let i = 0; i < bands.length; i++) {
        if (bandShift > 0) {
          for (const rp of bands[i].items) {
            rp.y += bandShift;
            rp.frameBottom += bandShift;
            nodeExtraY.set(rp.node.id, bandShift);
            const el = nodeEls.get(rp.node.id);
            if (el) el.style.top = `${rp.y}px`;
          }
        }
        const bandInfo = {
          idx: i,
          top: Math.min(...bands[i].items.map(rp => rp.y)),
          bottom: Math.max(...bands[i].items.map(rp => rp.y + rp.height)),
        };
        bandInfos.push(bandInfo);
        for (const rp of bands[i].items) nodeBandMap.set(rp.node.id, bandInfo);
        if (i < bands.length - 1) {
          const bandIds = new Set(bands[i].items.map(rp => rp.node.id));
          const nextIds = new Set(bands[i + 1].items.map(rp => rp.node.id));
          let minGap = 36;
          for (const {edge, labelEl} of renderedEdgeRefs) {
            if (edgeBranchMap.get(edge) !== branch || !edge.label) continue;
            const lh = labelEl?.offsetHeight || 26;
            if ((bandIds.has(edge.from) && nextIds.has(edge.to)) || (nextIds.has(edge.from) && bandIds.has(edge.to))) {
              minGap = Math.max(minGap, 52, lh + 28);
            } else if (spineNodeIds.has(edge.from) && nextIds.has(edge.to)) {
              minGap = Math.max(minGap, 52, lh * 2 + 28);
            } else if (nextIds.has(edge.from) && spineNodeIds.has(edge.to)) {
              minGap = Math.max(minGap, 52, lh + 28);
            }
          }
          const nextTop = Math.min(...bands[i + 1].items.map(rp => rp.y)) + bandShift;
          const needed = bandInfo.bottom + minGap - nextTop;
          if (needed > 0) bandShift += Math.ceil(needed);
        }
      }
      branchBandsMap.set(branch.id, bandInfos);
    }

    const padX = 28, padTop = 36, padBottom = 28;
    const rawRegions = new Map();
    let belowSpineShift = 0;
    let corridorShift = 0;

    for (const branch of activeBranches) {
      let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
      for (const node of branch.nodes) {
        const rp = renderedPos.get(node.id);
        if (!rp) continue;
        minX = Math.min(minX, rp.x);
        minY = Math.min(minY, rp.y);
        maxX = Math.max(maxX, rp.x + rp.width);
        maxY = Math.max(maxY, rp.y + rp.height);
      }
      if (!Number.isFinite(minX)) continue;
      let rx = minX - padX;
      const ry = minY - padTop;
      let rw = (maxX - minX) + padX * 2;
      const origin = renderedPos.get(branch.from);
      const bx = branch.bounds?.x ?? 0, by = branch.bounds?.y ?? 0;
      const bw = branch.bounds?.width ?? 0, bh = branch.bounds?.height ?? 0;
      const originOverlapsBounds = Boolean(
        origin &&
        origin.x + origin.width > bx && origin.x < bx + bw &&
        origin.y + origin.height > by && origin.y < by + bh,
      );
      if (branch.bounds && !originOverlapsBounds && minX >= bx + padX - 1 && maxX <= bx + bw - padX + 1) {
        rx = Math.min(rx, bx);
        rw = Math.max(maxX + padX - rx, bw);
      }
      const rh = (maxY - minY) + padTop + padBottom;
      const isBelowSpine = Boolean(origin && minY > origin.y + 40);
      rawRegions.set(branch.id, {x:rx, y:ry, width:rw, height:rh, isBelowSpine});
      if (isBelowSpine) {
        const corridorSafeBottom = (left, right, limitY) => {
          let safe = 0;
          for (const spineNode of data.graph.nodes) {
            const sr = renderedPos.get(spineNode.id);
            if (!sr || sr.y >= limitY) continue;
            if (sr.x < right && sr.x + sr.width > left) {
              safe = Math.max(safe, Math.round(sr.y + sr.height + (sr.hasTriggers ? 8 : 2)));
            }
          }
          return safe;
        };
        const spanLeft = Math.min(origin.x, rx);
        const spanRight = Math.max(origin.x + origin.width, rx + rw);
        let conflictBottom = origin.y + origin.height;
        for (const spineNode of data.graph.nodes) {
          const sr = renderedPos.get(spineNode.id);
          if (!sr || sr.y >= minY) continue;
          if (spineNode.id === branch.from || (sr.x < spanRight && sr.x + sr.width > spanLeft)) {
            conflictBottom = Math.max(conflictBottom, sr.y + sr.height);
          }
        }
        const minAllowedRy = conflictBottom + 56;
        if (ry < minAllowedRy) {
          belowSpineShift = Math.max(belowSpineShift, Math.ceil(minAllowedRy - ry));
        }
        for (const {edge, labelEl} of renderedEdgeRefs) {
          if (edgeBranchMap.get(edge) !== branch) continue;
          const esrc = renderedPos.get(edge.from);
          const edst = renderedPos.get(edge.to);
          if (esrc?.isSpine && edst && !edst.isSpine && edge.points.length >= 4 && edge.points[1][1] === edge.points[2][1]) {
            const busY = edge.points[1][1];
            if (edge.points.at(-1)[1] > edge.points[0][1] && busY < by) {
              const safeAy = Math.round(esrc.y + esrc.height + (esrc.hasTriggers ? 8 : 2));
              const spanSafe = corridorSafeBottom(Math.min(edge.points[1][0], edge.points[2][0]), Math.max(edge.points[1][0], edge.points[2][0]), by);
              const safeFloor = Math.max(safeAy, spanSafe);
              const lblOnBus = Boolean(edge.labelAt && edge.labelAt[1] < busY && (edge.points.length === 4 || Math.abs(edge.labelAt[1] - busY) <= Math.abs(edge.labelAt[1] - (edge.points[3]?.[1] ?? busY))));
              const topPad = lblOnBus ? Math.max(16, (busY - edge.labelAt[1]) + Math.ceil((labelEl?.offsetHeight || 24) / 2) + 8) : 16;
              if (busY < safeFloor + topPad) {
                const need = Math.ceil(safeFloor + topPad - busY);
                if (busY < by - 40) corridorShift = Math.max(corridorShift, need);
                else belowSpineShift = Math.max(belowSpineShift, need);
              }
            }
          } else if (esrc?.isSpine && edst && !edst.isSpine && edge.points.length === 2 && edge.label && labelEl?.offsetHeight) {
            const safeAy = Math.round(esrc.y + esrc.height + (esrc.hasTriggers ? 8 : 2));
            if (edge.points[1][1] <= by + 4 && ry < safeAy + labelEl.offsetHeight + 24) {
              belowSpineShift = Math.max(belowSpineShift, Math.ceil(safeAy + labelEl.offsetHeight + 24 - ry));
            }
          } else if (esrc && !esrc.isSpine && edst?.isSpine && edge.points.length === 6 && edge.points[3][1] === edge.points[4][1]) {
            const retBusY = edge.points[3][1];
            if (retBusY >= edge.points.at(-1)[1] && retBusY < by) {
              const safeBy = Math.round(edst.y + edst.height + (edst.hasTriggers ? 8 : 2));
              const spanSafe = corridorSafeBottom(Math.min(edge.points[3][0], edge.points[4][0]), Math.max(edge.points[3][0], edge.points[4][0]), by);
              const safeFloor = Math.max(safeBy, spanSafe);
              const topPad = labelEl?.offsetHeight ? Math.ceil(labelEl.offsetHeight / 2) + 8 : 16;
              if (retBusY < safeFloor + topPad) corridorShift = Math.max(corridorShift, Math.ceil(safeFloor + topPad - retBusY));
            }
          }
        }
      }
    }
    belowSpineShift = Math.max(belowSpineShift, corridorShift);

    branchRegionRects.clear();
    const branchShiftMap = new Map();
    for (const branch of activeBranches) {
      const rect = rawRegions.get(branch.id);
      if (!rect) continue;
      const dy = rect.isBelowSpine ? belowSpineShift : 0;
      branchShiftMap.set(branch.id, dy);
      if (dy > 0) {
        const shiftedBands = new Set();
        for (const node of branch.nodes) {
          const rp = renderedPos.get(node.id);
          const el = nodeEls.get(node.id);
          if (rp) {
            rp.y += dy;
            rp.frameBottom += dy;
            const info = nodeBandMap.get(node.id);
            if (info && !shiftedBands.has(info)) {
              shiftedBands.add(info);
              info.top += dy;
              info.bottom += dy;
            }
          }
          if (el && rp) el.style.top = `${rp.y}px`;
        }
      }
      const finalRect = {x:rect.x, y:rect.y + dy, width:rect.width, height:rect.height, dy};
      branchRegionRects.set(branch.id, finalRect);
      const regionEl = renderedRegionEls.get(branch.id);
      if (regionEl) {
        Object.assign(regionEl.style, {
          left: `${finalRect.x}px`,
          top: `${finalRect.y}px`,
          width: `${finalRect.width}px`,
          height: `${finalRect.height}px`,
        });
      }
    }

    let maxW = data.graph.width;
    let maxH = data.graph.height;
    for (const spineNode of data.graph.nodes) {
      const sr = renderedPos.get(spineNode.id);
      if (sr) maxH = Math.max(maxH, sr.y + sr.height + 40);
    }
    for (const branch of activeBranches) {
      const rect = branchRegionRects.get(branch.id);
      const dy = branchShiftMap.get(branch.id) || 0;
      maxW = Math.max(maxW, branch.bounds.x + branch.bounds.width, rect ? rect.x + rect.width : 0);
      maxH = Math.max(maxH, branch.bounds.y + branch.bounds.height + dy, rect ? rect.y + rect.height : 0);
    }
    view.width = maxW;
    view.height = maxH;
    canvas.style.width = `${view.width}px`;
    canvas.style.height = `${view.height}px`;
    if (connectionsSvg) connectionsSvg.setAttribute('viewBox', `0 0 ${view.width} ${view.height}`);

    const adjustedEdges = [];
    for (const {edge, pathEl, labelEl} of renderedEdgeRefs) {
      const pts = edge.points.map(p => [p[0], p[1]]);
      const labelAt = edge.labelAt ? [edge.labelAt[0], edge.labelAt[1]] : null;
      const ownerBranch = edgeBranchMap.get(edge);
      const dy = ownerBranch ? (branchShiftMap.get(ownerBranch.id) || 0) : 0;
      const rawBoundY = ownerBranch?.bounds?.y ?? 0;
      const src = renderedPos.get(edge.from);
      const dst = renderedPos.get(edge.to);

      if (ownerBranch && src?.isSpine && dst && !dst.isSpine) {
        const isBelow = rawRegions.get(ownerBranch.id)?.isBelowSpine;
        const dstExtra = nodeExtraY.get(dst.node.id) || 0;
        const endAtBox = Math.abs(pts.at(-1)[1] - rawBoundY) <= 4;
        const endDy = endAtBox ? dy : dy + dstExtra;
        const downward = pts.at(-1)[1] + endDy >= pts[0][1];
        if (endDy) pts[pts.length - 1][1] += endDy;

        const horizontallyAligned = pts[0][0] > src.x + 2 && pts[0][0] < src.x + src.width - 2;
        if (downward && horizontallyAligned && pts.at(-1)[1] > src.frameBottom) {
          const safeAy = Math.round(src.y + src.height + (src.hasTriggers ? 8 : 2));
          if (src.hasTriggers) {
            const straightDownStart = pts.length >= 2 && pts[1][0] === pts[0][0] && pts[1][1] > safeAy + 16;
            if (pts[0][1] < safeAy - 2 || (pts[0][1] > safeAy + 16 && straightDownStart)) {
              pts[0][1] = safeAy;
            }
          } else if (pts[0][1] < src.y + src.height - 2) {
            pts[0][1] = Math.round(src.y + src.height);
          }
        }

        const origY1 = pts.length >= 4 ? pts[1][1] : 0;
        const origGutterY = pts.length >= 6 ? pts[3][1] : 0;
        let deltaSeg1 = 0;
        let deltaGutter = 0;
        if (pts.length >= 4 && pts[1][1] === pts[2][1]) {
          const oldMid = pts[1][1];
          if (oldMid >= rawBoundY - 40) {
            const inc = isBelow && oldMid > rawBoundY + 40 ? dy + dstExtra : dy;
            pts[1][1] = pts[2][1] += inc;
          } else if (downward) {
            if (dy > 0 && corridorShift > 0) pts[1][1] = pts[2][1] += corridorShift;
            const segEndRaw = pts.length === 4 ? pts[3][1] : (pts[3][1] >= rawBoundY - 40 ? pts[3][1] + (isBelow && pts[3][1] > rawBoundY + 40 ? dy + dstExtra : dy) : pts[3][1]);
            const lblOnBus = Boolean(labelAt && labelAt[1] < oldMid && (pts.length === 4 || Math.abs(labelAt[1] - oldMid) <= Math.abs(labelAt[1] - origGutterY)));
            const busPad = lblOnBus ? Math.max(16, (oldMid - labelAt[1]) + Math.ceil((labelEl?.offsetHeight || 24) / 2) + 8) : 16;
            const minMid = pts[0][1] + busPad;
            const maxMid = segEndRaw - 16;
            if (pts[1][1] < minMid || pts[1][1] > maxMid) {
              pts[1][1] = pts[2][1] = maxMid >= minMid ? Math.min(maxMid, Math.max(minMid, pts[1][1])) : Math.round((pts[0][1] + segEndRaw) / 2);
            }
          }
          deltaSeg1 = pts[1][1] - oldMid;
        }
        const startIdx = pts.length >= 4 && pts[1][1] === pts[2][1] ? 3 : 1;
        for (let i = startIdx; i < pts.length - 1; i++) {
          if (pts[i][1] >= rawBoundY - 40) {
            const inc = isBelow && pts[i][1] > rawBoundY + 40 ? dy + dstExtra : dy;
            pts[i][1] += inc;
            deltaGutter = inc;
          }
        }
        const dstBand = nodeBandMap.get(dst.node.id);
        if (dstBand && dstBand.idx > 0 && ((pts.length === 6 && pts[3][1] === pts[4][1]) || (pts.length === 4 && pts[1][1] === pts[2][1] && origY1 > rawBoundY + 40))) {
          const prevBand = branchBandsMap.get(ownerBranch.id)?.[dstBand.idx - 1];
          const gPad = labelEl?.offsetHeight ? labelEl.offsetHeight + 8 : 12;
          if (prevBand && prevBand.bottom < dstBand.top) {
            const targetGutter = Math.round((prevBand.bottom + dstBand.top) / 2);
            if (pts.length === 6 && (dstExtra || pts[3][1] < prevBand.bottom + gPad || pts[3][1] > dstBand.top - 12)) {
              pts[3][1] = pts[4][1] = targetGutter;
              deltaGutter = targetGutter - origGutterY;
            } else if (pts.length === 4 && (dstExtra || pts[1][1] < prevBand.bottom + gPad || pts[1][1] > dstBand.top - 12)) {
              pts[1][1] = pts[2][1] = targetGutter;
              deltaSeg1 = targetGutter - origY1;
            }
          }
        }
        if (labelAt) {
          if (pts.length === 2 && downward) {
            const halfH = labelEl?.offsetHeight ? Math.ceil(labelEl.offsetHeight / 2) + 8 : 16;
            if (labelAt[1] >= rawBoundY) {
              const inc = isBelow && labelAt[1] > rawBoundY + 40 ? dy + dstExtra : dy;
              const prevBand = dstBand?.idx > 0 && labelAt[1] > rawBoundY + 40 ? branchBandsMap.get(ownerBranch.id)?.[dstBand.idx - 1] : null;
              if (prevBand && prevBand.bottom < dstBand.top && (dstExtra || labelAt[1] + inc < prevBand.bottom + halfH || labelAt[1] + inc > dstBand.top - halfH)) {
                labelAt[1] = Math.round((prevBand.bottom + dstBand.top) / 2);
              } else {
                labelAt[1] += inc;
              }
            } else if (pts[1][1] - pts[0][1] >= halfH * 2) {
              labelAt[1] = Math.min(pts[1][1] - halfH, Math.max(pts[0][1] + halfH, labelAt[1]));
            } else {
              labelAt[1] = Math.round((pts[0][1] + pts[1][1]) / 2);
            }
          } else if (pts.length === 4 && pts[1][1] === pts[2][1]) {
            labelAt[1] += deltaSeg1;
          } else if (pts.length >= 6 && pts[1][1] === pts[2][1]) {
            labelAt[1] += Math.abs(labelAt[1] - origY1) <= Math.abs(labelAt[1] - origGutterY) ? deltaSeg1 : deltaGutter;
          } else if (labelAt[1] >= rawBoundY - 40) {
            labelAt[1] += (isBelow && labelAt[1] > rawBoundY + 40 ? dy + dstExtra : dy);
          }
        }
      } else if (ownerBranch && src && !src.isSpine && dst?.isSpine) {
        const srcExtra = nodeExtraY.get(src.node.id) || 0;
        const srcShift = dy + srcExtra;
        if (srcShift) pts[0][1] += srcShift;
        if (pts.at(-1)[0] > dst.x + 2 && pts.at(-1)[0] < dst.x + dst.width - 2 && src.y > dst.frameBottom && pts.at(-1)[1] < dst.y + dst.height + (dst.hasTriggers ? 8 : 2)) {
          pts[pts.length - 1][1] = Math.round(dst.y + dst.height + (dst.hasTriggers ? 8 : 2));
        }
        if (pts.length === 6 && pts[1][1] === pts[2][1] && pts[3][1] === pts[4][1]) {
          const origEsc = pts[1][1];
          const origRet = pts[3][1];
          const srcBand = nodeBandMap.get(src.node.id);
          let targetEsc = origEsc + (srcBand && srcBand.idx === 0 ? dy : srcShift);
          if (srcBand && srcBand.idx > 0) {
            const prevBand = branchBandsMap.get(ownerBranch.id)?.[srcBand.idx - 1];
            const gPad = labelEl?.offsetHeight ? Math.ceil(labelEl.offsetHeight / 2) + 4 : 12;
            if (prevBand && prevBand.bottom < srcBand.top && (srcExtra || targetEsc < prevBand.bottom + gPad || targetEsc > srcBand.top - gPad)) {
              targetEsc = Math.round((prevBand.bottom + srcBand.top) / 2);
            }
          }
          pts[1][1] = pts[2][1] = targetEsc;
          const deltaEsc = targetEsc - origEsc;
          const targetRet = origRet >= edge.points.at(-1)[1] ? origRet + dy : origRet;
          pts[3][1] = pts[4][1] = targetRet;
          const deltaRet = targetRet - origRet;
          if (labelAt) labelAt[1] += Math.abs(labelAt[1] - origEsc) <= Math.abs(labelAt[1] - origRet) ? deltaEsc : deltaRet;
        } else {
          for (let i = 1; i < pts.length - 1; i++) {
            if (pts[i][1] >= rawBoundY - 40) {
              pts[i][1] += pts[i][1] > rawBoundY + 40 ? srcShift : dy;
            }
          }
          if (labelAt && labelAt[1] >= rawBoundY - 40) {
            labelAt[1] += labelAt[1] > rawBoundY + 40 ? srcShift : dy;
          }
        }
      } else if (ownerBranch && src && dst && !src.isSpine && !dst.isSpine) {
        const srcExtra = nodeExtraY.get(src.node.id) || 0;
        const dstExtra = nodeExtraY.get(dst.node.id) || 0;
        const startShift = dy + srcExtra;
        const endShift = dy + dstExtra;
        const midShift = dy + Math.max(srcExtra, dstExtra);
        if (startShift) pts[0][1] += startShift;
        if (pts.length > 1 && endShift) pts[pts.length - 1][1] += endShift;
        for (let i = 1; i < pts.length - 1; i++) pts[i][1] += midShift;
        if (labelAt) labelAt[1] += (pts.length === 2 && pts[0][1] === pts[1][1] ? startShift : midShift);

        const fromBottom = pts[0][0] > src.x + 2 && pts[0][0] < src.x + src.width - 2 && pts.at(-1)[1] > src.y + src.height;
        if (fromBottom && pts[0][1] < src.y + src.height) pts[0][1] = Math.round(src.y + src.height);
        const intoBottom = pts.at(-1)[0] > dst.x + 2 && pts.at(-1)[0] < dst.x + dst.width - 2 && pts[0][1] > dst.y + dst.height;
        if (intoBottom && pts.at(-1)[1] < dst.y + dst.height) pts[pts.length - 1][1] = Math.round(dst.y + dst.height);

        const srcBand = nodeBandMap.get(src.node.id);
        const dstBand = nodeBandMap.get(dst.node.id);
        if (pts.length === 4 && pts[1][1] === pts[2][1]) {
          const bandPad = labelEl?.offsetHeight ? Math.ceil(labelEl.offsetHeight / 2) + 4 : 12;
          if (srcBand && dstBand && srcBand.idx !== dstBand.idx) {
            const upperBottom = srcBand.idx < dstBand.idx ? srcBand.bottom : dstBand.bottom;
            const lowerTop = srcBand.idx < dstBand.idx ? dstBand.top : srcBand.top;
            if (upperBottom < lowerTop && (srcExtra || dstExtra || pts[0][1] !== edge.points[0][1] + dy || pts[3][1] !== edge.points[3][1] + dy || pts[1][1] < upperBottom + bandPad || pts[1][1] > lowerTop - bandPad)) {
              const oldMid = pts[1][1];
              const targetMid = Math.round((upperBottom + lowerTop) / 2);
              pts[1][1] = pts[2][1] = targetMid;
              if (labelAt) labelAt[1] += (targetMid - oldMid);
            }
          } else if (pts[1][1] < pts[0][1] + 12 && pts[3][1] > pts[0][1] + 24) {
            const oldMid = pts[1][1];
            const nextMid = Math.round((pts[0][1] + pts[3][1]) / 2);
            pts[1][1] = pts[2][1] = nextMid;
            if (labelAt) labelAt[1] += (nextMid - oldMid);
          }
        } else if (pts.length === 2 && pts[0][0] === pts[1][0] && labelAt) {
          if (srcBand && dstBand && srcBand.idx !== dstBand.idx) {
            const upperBottom = srcBand.idx < dstBand.idx ? srcBand.bottom : dstBand.bottom;
            const lowerTop = srcBand.idx < dstBand.idx ? dstBand.top : srcBand.top;
            if (upperBottom < lowerTop) labelAt[1] = Math.round((upperBottom + lowerTop) / 2);
          } else {
            labelAt[1] = Math.round((pts[0][1] + pts[1][1]) / 2);
          }
        }
      }

      pathEl.setAttribute('d', connectorPath(pts));
      if (labelEl && labelAt) {
        labelEl.style.left = `${labelAt[0]}px`;
        labelEl.style.top = `${labelAt[1]}px`;
        if (pts.length === 2 && pts[0][1] === pts[1][1]) {
          const avail = Math.abs(pts[1][0] - pts[0][0]) - 24;
          if (avail > 0) labelEl.style.maxWidth = `${Math.max(24, avail)}px`;
          const lh = labelEl.offsetHeight;
          if (labelAt[1] < pts[0][1] && lh > 0) {
            const safeTop = pts[0][1] - Math.ceil(lh / 2) - 7;
            if (safeTop < labelAt[1]) {
              labelAt[1] = safeTop;
              labelEl.style.top = `${labelAt[1]}px`;
            }
          }
        } else {
          labelEl.style.removeProperty('max-width');
        }
      }
      adjustedEdges.push(labelAt ? {...edge, points:pts, labelAt} : {...edge, points:pts});
    }
    view.edges = adjustedEdges;
  }
  function render() {
    imageBindings.length = 0;
    nodeEls.clear();
    renderedEdgeRefs = [];
    renderedRegionEls = new Map();
    canvas.replaceChildren();
    canvas.style.width = `${view.width}px`; canvas.style.height = `${view.height}px`;
    const newNodeIDs = freshlyExpandedBranch ? new Set(freshlyExpandedBranch.nodes.map(n => n.id)) : null;
    const newEdges = freshlyExpandedBranch ? new Set(freshlyExpandedBranch.edges) : null;
    const edges = svg('svg', {class:'connections', viewBox:`0 0 ${view.width} ${view.height}`, 'aria-hidden':'true'},
      svg('defs', {}, ...['neutral', 'error'].flatMap(tone => [
        svg('marker', {id:`arrow-${tone}`, viewBox:'0 0 8 8', refX:6, refY:4, markerWidth:8.8, markerHeight:8.8, markerUnits:'userSpaceOnUse', orient:'auto'},
          svg('path', {class:`arrow-head ${tone}`, d:'M 2 0 L 6 4 L 2 8'})),
        svg('marker', {id:`arrow-${tone}-trace`, viewBox:'0 0 8 8', refX:6, refY:4, markerWidth:8.8, markerHeight:8.8, markerUnits:'userSpaceOnUse', orient:'auto'},
          svg('path', {class:`arrow-head ${tone} trace`, d:'M 2 0 L 6 4 L 2 8'})),
      ])));
    connectionsSvg = edges;
    const labels = [];
    const animateEdgeEls = [];
    for (const edge of view.edges) {
      const tone = edge.tone === 'error' ? 'error' : 'neutral';
      const pathEl = svg('path', {class:`connection ${tone}`, 'data-tone':tone, 'data-from':edge.from, 'data-to':edge.to, d:connectorPath(edge.points), 'marker-end':`url(#arrow-${tone})`});
      edges.append(pathEl);
      if (newEdges?.has(edge)) animateEdgeEls.push(pathEl);
      const labelEl = edge.label ? make('span', {class:'edge-label', 'data-from':edge.from, 'data-to':edge.to, style:`left:${edge.labelAt[0]}px;top:${edge.labelAt[1]}px;`}, edge.label) : null;
      if (labelEl) labels.push(labelEl);
      renderedEdgeRefs.push({edge, pathEl, labelEl});
    }
    canvas.append(edges);
    let staggerIndex = 0;
    for (const node of view.nodes) {
      const wrapper = make('article', {class:`journey-node${data.graph.nodes.includes(node) ? '' : ' branch-node'}`, id:`node-${node.id}`, 'data-node':node.id, tabindex:'-1', style:`left:${node.x}px;top:${node.y}px;width:${node.width || 160}px;`});
      if (node.kind === 'screen') {
        const screen = data.screens[node.screen];
        const variant = variantFor(screen);
        const priority = node.x < 1400 && node.y < 900 ? 'high' : 'low';
        const binding = {node, screen, button: null, layers: {light: null, dark: null}, failed: false};
        const image = createLayerImage(binding, theme, {priority, standby: false});
        const button = make('button', {class:'screen-button smooth-corners', type:'button', 'data-platform':platformFor(screen), 'aria-label':`Enlarge: ${node.title}`, onClick:() => {
          if (binding.failed || button.hasAttribute('data-failed')) {
            binding.layers[theme] = null;
            const retried = createLayerImage(binding, theme, {priority:'high', standby:false});
            restoreBindingLayers(binding);
            retried.src = variantFor(screen).src;
          } else openScreen(node, button);
        }}, image);
        setLqip(button, variant);
        binding.button = button;
        imageBindings.push(binding);
        const frame = make('div', {class:'screen-frame'}, button);
        const branches = (data.branches || []).filter(branch => branch.from === node.id);
        for (const branch of branches) {
          if (branch.hotspot) {
            const [x, y, width, height] = branch.hotspot;
            frame.append(make('button', {class:'screen-hotspot', type:'button', 'aria-label':branch.action, 'aria-expanded':expanded.has(branch.id), style:`left:${x}%;top:${y}%;width:${width}%;height:${height}%;`, onClick:() => toggleBranch(branch)}));
          }
        }
        const branchControls = branches.length
          ? [make('div', {class:'branch-triggers'}, ...branches.map(branchButton))]
          : [];
        wrapper.append(make('h2', {class:'screen-title'}, node.title), make('p', {class:'screen-state'}, node.state || '', screen.historical ? ` · ${screen.versionLabel}` : ''), frame, ...branchControls);
      } else if (node.kind === 'decision') {
        wrapper.classList.add('decision');
        wrapper.append(svg('svg', {class:'decision-outline', viewBox:'0 0 160 76', preserveAspectRatio:'none', 'aria-hidden':'true'}, svg('polygon', {points:'14,1 146,1 159,38 146,75 14,75 1,38'})), make('span', {}, node.title));
      } else {
        wrapper.classList.add('text-node'); wrapper.append(make('strong', {}, node.title));
        if (node.state) wrapper.append(make('small', {}, node.state));
      }
      const outgoing = view.edges.filter(edge => edge.from === node.id);
      if (outgoing.length) wrapper.append(make('p', {class:'sr-only'}, outgoing.map(edge => `${edge.label || 'Continue'} → ${view.nodes.find(target => target.id === edge.to).title}`).join('; ')));
      canvas.append(wrapper);
      nodeEls.set(node.id, wrapper);
      // Staggered spring reveal for newly expanded branch cards.
      if (newNodeIDs?.has(node.id) && !reducedMotion.matches) {
        wrapper.animate([
          {opacity:0, transform:'translate3d(0, 12px, 0) scale(0.97)'},
          {opacity:1, transform:'translate3d(0, 0, 0) scale(1)'},
        ], {duration:320, delay:Math.min(staggerIndex++ * 36, 220), easing:SPRING_SNAPPY, fill:'backwards'});
      }
    }
    canvas.append(...labels);
    // Spatial in-canvas frames for expanded branches with zoom-compensated Collapse controls.
    for (const branch of (data.branches || []).filter(b => expanded.has(b.id))) {
      const region = make('section', {
        class:'branch-region smooth-corners',
        'data-branch':branch.id,
        'aria-label':branch.title,
      },
        make('button', {
          class:'control branch-collapse',
          type:'button',
          'aria-label':`Collapse ${branch.title}`,
          title:`Collapse ${branch.title}`,
          onClick:() => toggleBranch(branch, false),
        }, icon('close')));
      canvas.prepend(region);
      renderedRegionEls.set(branch.id, region);
      if (freshlyExpandedBranch === branch && !reducedMotion.matches) {
        region.animate([
          {opacity:0, transform:'scale(0.985)'},
          {opacity:1, transform:'scale(1)'},
        ], {duration:280, easing:SPRING_SNAPPY});
      }
    }
    syncGraphLayout();
    if (animateEdgeEls.length && !reducedMotion.matches) {
      for (const pathEl of animateEdgeEls) {
        const len = pathEl.getTotalLength?.() || 0;
        if (len > 0) {
          pathEl.animate([
            {strokeDasharray:`${len}`, strokeDashoffset:`${len}`, opacity:0.35},
            {strokeDasharray:`${len}`, strokeDashoffset:'0', opacity:1},
          ], {duration:360, easing:EASE_OUT});
        }
      }
    }
    commitCamera(true);
    if (initialLoadSettled) scheduleOppositeThemeWarmup(220);
    announcement.textContent = `${data.title}, complete user journey, ${view.nodes.filter(node => node.kind === 'screen').length} screen states`;
  }
  document.fonts?.ready?.then(() => {
    if (signal.aborted || !view) return;
    syncGraphLayout();
    if (fitting && !motion) fitCanvas({animate:false});
    else if (!motion && pointers.size === 0) commitCamera(true);
  });
  function resolveNode(id) {
    const targetID = data.nodeAliases?.[id] || id;
    if (!targetID) return null;
    const branch = (data.branches || []).find(branch => branch.nodes.some(node => node.id === targetID));
    if (branch && !expanded.has(branch.id)) { expanded.add(branch.id); rebuildView(); render(); }
    return view.nodes.find(item => item.id === targetID) || null;
  }
  function locateNode(node, {animate = false} = {}) {
    if (!node) { fitting = false; flyTo(0, 0, 1, {animate}); return; }
    const element = nodeEls.get(node.id);
    if (!element) return;
    const rp = renderedPos.get(node.id);
    focusBounds({x:rp ? rp.x : node.x, y:rp ? rp.y : node.y, width:element.offsetWidth, height:element.offsetHeight}, {animate});
  }
  let locatedID;
  function applyLocation(initial = false) {
    if (!dialog.open) finishDetail({animate:false});
    const params = new URLSearchParams(location.search);
    const nodeID = params.get('node');
    const detailNode = resolveNode(params.get('detail'));
    const target = detailNode?.kind === 'screen' ? detailNode : null;
    const relocate = initial || nodeID !== locatedID;
    if (!target) closeDetail({restore:!relocate, animate:!relocate});
    if (relocate) {
      locatedID = nodeID;
      locateNode(nodeID ? resolveNode(nodeID) : target, {animate:!initial});
    }
    if (!target) {
      if (params.has('detail')) history.replaceState(history.state, '', detailURL(null));
    } else if (detail.node?.id !== target.id) showDetail(target, triggerFor(target), {animate:!initial});
  }

  // ---------------------------------------------------------------------------
  // Floating Controls & Resize Observer
  // ---------------------------------------------------------------------------
  const returnFocusAfterPointer = event => { if (event.detail !== 0) viewport.focus({preventScroll:true}); };
  zoomOut.addEventListener('click', event => {
    syncViewportMetrics();
    zoomAroundSpring(targetScaleForStep(-1), vpWidth / 2, vpHeight / 2);
    returnFocusAfterPointer(event);
  });
  zoomIn.addEventListener('click', event => {
    syncViewportMetrics();
    zoomAroundSpring(targetScaleForStep(1), vpWidth / 2, vpHeight / 2);
    returnFocusAfterPointer(event);
  });
  fit.addEventListener('click', event => { fitCanvas({animate:true}); returnFocusAfterPointer(event); });
  const vpResizeObs = new ResizeObserver(() => {
    syncViewportMetrics();
    if (fitting) fitCanvas({animate:false});
    else if (!motion && pointers.size === 0) commitCamera(true);
  });
  vpResizeObs.observe(viewport);
  observers.push(vpResizeObs);
  window.addEventListener('resize', syncViewportMetrics, {passive:true, signal});

  // ---------------------------------------------------------------------------
  // High-Frequency Unified Pointer Pipeline (Mouse, Pen, Multi-Touch)
  // ---------------------------------------------------------------------------
  const pointers = new Map();
  let drag = null;
  let pinch = null;
  let samples = [];
  let suppressPanClick = false;
  let spaceHeld = false;

  function recordSample(x, y, t) {
    samples.push({x, y, t});
    const cutoff = t - 95;
    while (samples.length > 2 && samples[0].t < cutoff) samples.shift();
    if (samples.length > 24) samples.shift();
  }

  function computeReleaseVelocity(now) {
    if (samples.length < 3) return [0, 0];
    const newest = samples[samples.length - 1];
    if (now - newest.t > 85) return [0, 0];
    const totalDt = newest.t - samples[0].t;
    const totalDist = Math.hypot(newest.x - samples[0].x, newest.y - samples[0].y);
    if (totalDt < 16 || totalDist < 36) return [0, 0];
    let vx = 0, vy = 0, hasInit = false;
    for (let i = 1; i < samples.length; i++) {
      const dt = samples[i].t - samples[i - 1].t;
      if (dt <= 0.25) continue;
      const ivx = (samples[i].x - samples[i - 1].x) / dt;
      const ivy = (samples[i].y - samples[i - 1].y) / dt;
      if (!hasInit) { vx = ivx; vy = ivy; hasInit = true; }
      else { vx = 0.45 * ivx + 0.55 * vx; vy = 0.45 * ivy + 0.55 * vy; }
    }
    if (!hasInit) return [0, 0];
    const speed = Math.hypot(vx, vy);
    if (speed > MAX_FLING_SPEED) {
      const ratio = MAX_FLING_SPEED / speed;
      vx *= ratio; vy *= ratio;
    }
    return [vx, vy];
  }

  function releasePointer(id) {
    if (viewport.hasPointerCapture(id)) {
      try { viewport.releasePointerCapture(id); } catch {}
    }
  }

  function cancelGesture() {
    for (const id of pointers.keys()) releasePointer(id);
    pointers.clear();
    drag = null;
    pinch = null;
    samples.length = 0;
    viewport.classList.remove('is-panning');
    if (isOutOfBounds() && !motion) settleBoundsIfNeeded();
  }

  function beginSingleDrag(id, x, y, pointerType, buttonMask, forcePan, active = false) {
    const b = cameraBounds(cam.scale);
    drag = {
      id, pointerType, buttonMask, forcePan, active,
      startX:x, startY:y, lastX:x, lastY:y,
      rawX:invertRubber(cam.x, b.minX, b.maxX, vpWidth),
      rawY:invertRubber(cam.y, b.minY, b.maxY, vpHeight),
    };
    samples = [{x, y, t:performance.now()}];
    if (active) {
      fitting = false;
      try { viewport.setPointerCapture(id); } catch {}
      viewport.classList.add('is-panning');
    }
  }

  function beginPinch() {
    const [p1, p2] = [...pointers.values()];
    const midX = (p1.x + p2.x) / 2;
    const midY = (p1.y + p2.y) / 2;
    const dist = Math.max(1, Math.hypot(p2.x - p1.x, p2.y - p1.y));
    const sx = midX - vpLeft;
    const sy = midY - vpTop;
    drag = null;
    fitting = false;
    pinch = {
      startDist: dist,
      startScale: cam.scale,
      anchorWX: (sx - cam.x) / cam.scale,
      anchorWY: (sy - cam.y) / cam.scale,
    };
    samples = [{x:midX, y:midY, t:performance.now()}];
    for (const id of pointers.keys()) {
      try { viewport.setPointerCapture(id); } catch {}
    }
    viewport.classList.add('is-panning');
  }

  viewport.addEventListener('pointerdown', event => {
    skipActiveThemeTransition();
    if (dialog.open) return;
    clearFlipGhost();
    const caughtGlide = motion?.mode === 'inertia' && (motion.traveled || 0) > 8 && Math.hypot(motion.vx, motion.vy) > 0.15;
    stopMotion();
    syncViewportMetrics();
    suppressPanClick = caughtGlide;
    const isMouse = event.pointerType === 'mouse';
    const isMiddle = isMouse && event.button === 1;
    const isSpaceDrag = isMouse && event.button === 0 && spaceHeld;
    const forcePan = isMiddle || isSpaceDrag;
    if (isMouse && event.button !== 0 && event.button !== 1) return;
    const control = event.target.closest('button, a, input, select, textarea, summary');
    if (!forcePan && control && !control.matches('.screen-button')) {
      if (event.pointerType !== 'touch' || pointers.size === 0) return;
    }
    if (forcePan) event.preventDefault();
    if (isMouse) {
      for (const id of pointers.keys()) releasePointer(id);
      pointers.clear();
      pinch = null;
    }
    if (pointers.size >= 2) return;
    pointers.set(event.pointerId, {x:event.clientX, y:event.clientY, type:event.pointerType});
    if (pointers.size === 2) {
      beginPinch();
      return;
    }
    const buttonMask = isMiddle ? 4 : 1;
    beginSingleDrag(event.pointerId, event.clientX, event.clientY, event.pointerType, buttonMask, forcePan, forcePan);
  });

  viewport.addEventListener('pointermove', event => {
    if (!pointers.has(event.pointerId)) return;
    if (event.pointerType === 'mouse' && drag && !(event.buttons & drag.buttonMask)) {
      cancelGesture();
      return;
    }
    const coalesced = event.getCoalescedEvents?.();
    const list = coalesced?.length ? coalesced : [event];
    const latest = list[list.length - 1];
    const entry = pointers.get(event.pointerId);
    entry.x = latest.clientX;
    entry.y = latest.clientY;

    if (pinch && pointers.size === 2) {
      event.preventDefault();
      const [p1, p2] = [...pointers.values()];
      const midX = (p1.x + p2.x) / 2;
      const midY = (p1.y + p2.y) / 2;
      const dist = Math.max(1, Math.hypot(p2.x - p1.x, p2.y - p1.y));
      cam.scale = clamp(pinch.startScale * (dist / pinch.startDist), MIN_SCALE, MAX_SCALE);
      cam.x = (midX - vpLeft) - pinch.anchorWX * cam.scale;
      cam.y = (midY - vpTop) - pinch.anchorWY * cam.scale;
      recordSample(midX, midY, latest.timeStamp || performance.now());
      commitCamera(false);
      return;
    }

    if (!drag || drag.id !== event.pointerId) return;
    const threshold = drag.pointerType === 'touch' ? 6 : 4;
    if (!drag.active) {
      if (Math.hypot(latest.clientX - drag.startX, latest.clientY - drag.startY) < threshold) return;
      drag.active = true;
      fitting = false;
      try { viewport.setPointerCapture(event.pointerId); } catch {}
      viewport.classList.add('is-panning');
    }
    event.preventDefault();
    for (const sample of list) {
      drag.rawX += sample.clientX - drag.lastX;
      drag.rawY += sample.clientY - drag.lastY;
      drag.lastX = sample.clientX;
      drag.lastY = sample.clientY;
      recordSample(sample.clientX, sample.clientY, sample.timeStamp || performance.now());
    }
    const b = cameraBounds(cam.scale);
    cam.x = applyRubber(drag.rawX, b.minX, b.maxX, vpWidth);
    cam.y = applyRubber(drag.rawY, b.minY, b.maxY, vpHeight);
    commitCamera(false);
  });

  const endPointer = event => {
    if (!pointers.has(event.pointerId)) return;
    const wasPinch = Boolean(pinch);
    const wasActive = wasPinch || Boolean(drag?.active);
    releasePointer(event.pointerId);
    pointers.delete(event.pointerId);

    if (wasPinch && pointers.size === 1) {
      pinch = null;
      const [[remId, rem]] = [...pointers.entries()];
      beginSingleDrag(remId, rem.x, rem.y, rem.type, 1, true, true);
      return;
    }

    const now = event.timeStamp || performance.now();
    const [vx, vy] = wasActive ? computeReleaseVelocity(now) : [0, 0];
    drag = null;
    pinch = null;
    samples.length = 0;
    viewport.classList.remove('is-panning');
    if (wasActive) {
      suppressPanClick = true;
      if (event.type === 'pointerup') startInertia(vx, vy);
      else settleBoundsIfNeeded();
      if (!motion) commitCamera(true);
    }
  };
  window.addEventListener('pointerup', endPointer, {capture:true, signal});
  window.addEventListener('pointercancel', endPointer, {capture:true, signal});
  viewport.addEventListener('lostpointercapture', endPointer);
  window.addEventListener('blur', () => {
    spaceHeld = false;
    viewport.classList.remove('is-space-pan');
    cancelGesture();
    gesture = null;
  }, {signal});
  window.addEventListener('pagehide', cancelGesture, {signal});

  viewport.addEventListener('click', event => {
    if (!suppressPanClick || event.detail === 0) return;
    suppressPanClick = false;
    event.preventDefault(); event.stopPropagation();
  }, true);

  viewport.addEventListener('dblclick', event => {
    if (dialog.open) return;
    if (event.target.closest('button, a, input, select, textarea, summary, .journey-node')) return;
    syncViewportMetrics();
    const fitted = fitMetrics();
    if (fitting || Math.abs(cam.scale - fitted.scale) < 0.04) {
      fitting = false;
      const targetScale = clamp(Math.max(1, fitted.scale * 2), MIN_SCALE, 2);
      const sx = event.clientX - vpLeft;
      const sy = event.clientY - vpTop;
      const wx = (sx - cam.x) / cam.scale;
      const wy = (sy - cam.y) / cam.scale;
      flyTo(vpWidth / 2 - wx * targetScale, vpHeight / 2 - wy * targetScale, targetScale, {animate:true});
    } else {
      fitCanvas({animate:true});
    }
  });

  // Delegated flow-edge hover tracing & hover pre-decode (zero per-node listeners).
  let tracedNodeId = null;
  function setTracedNode(id) {
    if (id === tracedNodeId) return;
    tracedNodeId = id;
    const svgEl = canvas.querySelector('.connections');
    if (!svgEl) return;
    const active = Boolean(id);
    canvas.classList.toggle('has-trace', active);
    svgEl.classList.toggle('has-trace', active);
    for (const path of svgEl.querySelectorAll('.connection')) {
      const tone = path.dataset.tone || 'neutral';
      if (id && path.dataset.from === id) {
        path.dataset.trace = 'out';
        path.setAttribute('marker-end', `url(#arrow-${tone}-trace)`);
      } else if (id && path.dataset.to === id) {
        path.dataset.trace = 'in';
        path.setAttribute('marker-end', `url(#arrow-${tone}-trace)`);
      } else {
        delete path.dataset.trace;
        path.setAttribute('marker-end', `url(#arrow-${tone})`);
      }
    }
    for (const label of canvas.querySelectorAll('.edge-label')) {
      if (id && (label.dataset.from === id || label.dataset.to === id)) label.dataset.trace = '1';
      else delete label.dataset.trace;
    }
  }
  canvas.addEventListener('pointerover', event => {
    if (event.pointerType !== 'mouse' || pointers.size > 0) return;
    const nodeEl = event.target.closest('.journey-node');
    setTracedNode(nodeEl?.dataset.node || null);
    const img = event.target.closest('.screen-button')?.querySelector('img.is-active, img');
    if (img) img.decode?.().catch(() => {});
  });
  canvas.addEventListener('pointerleave', () => setTracedNode(null));

  // ---------------------------------------------------------------------------
  // Keyboard Spatial Navigation, Detail Wheel Stepping & Spacebar Hand Tool
  // ---------------------------------------------------------------------------
  const isEditableTarget = target => Boolean(target?.closest?.('input, textarea, select, [contenteditable]'));
  const isActivatableControl = target => Boolean(target?.closest?.('button, a, summary, input, textarea, select'));

  const isScopeActive = () => standalone || dialog.open || paletteOpen || root.contains(getActiveElement()) || (isShadow && document.activeElement === rootNode.host);

  window.addEventListener('keydown', event => {
    if (!isScopeActive()) return;
    const target = event.composedPath?.()[0] || event.target;
    const mod = event.ctrlKey || event.metaKey;
    // Cmd/Ctrl+K toggles the spatial quick-jump command palette anywhere outside detail.
    if (mod && event.key.toLowerCase() === 'k' && !dialog.open) {
      event.preventDefault();
      if (paletteOpen) closePalette(); else openPalette();
      return;
    }
    if (paletteOpen || isEditableTarget(target)) return;
    // '/' opens quick-jump palette when canvas is focused.
    if (event.key === '/' && !mod && !event.altKey && !dialog.open && !isActivatableControl(target)) {
      event.preventDefault();
      openPalette();
      return;
    }
    // 'M' toggles the spatial minimap.
    if (event.key.toLowerCase() === 'm' && !mod && !event.altKey && !dialog.open && !isActivatableControl(target)) {
      event.preventDefault();
      minimapUserHidden = !minimapUserHidden;
      drawMinimap();
      return;
    }
    // Arrow keys spin smoothly through the focus wheel while the detail is open.
    if (dialog.open) {
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      if (detailZoom > 1) return;
      const idx = sequence.findIndex(entry => entry.node.id === detail.node?.id);
      if (idx < 0) return;
      if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
        if (sequence[idx - 1]) { event.preventDefault(); switchDetail(sequence[idx - 1].node); }
      } else if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
        if (sequence[idx + 1]) { event.preventDefault(); switchDetail(sequence[idx + 1].node); }
      }
      return;
    }
    if (event.code === 'Space' && !mod && !event.altKey) {
      if (isActivatableControl(target)) return;
      event.preventDefault();
      if (!spaceHeld) {
        spaceHeld = true;
        viewport.classList.add('is-space-pan');
      }
      return;
    }
    if (event.key === '+' || event.key === '=') {
      if (mod || !isActivatableControl(target)) {
        event.preventDefault();
        syncViewportMetrics();
        zoomAroundSpring(targetScaleForStep(1), vpWidth / 2, vpHeight / 2);
      }
      return;
    }
    if (event.key === '-' || event.key === '_') {
      if (mod || !isActivatableControl(target)) {
        event.preventDefault();
        syncViewportMetrics();
        zoomAroundSpring(targetScaleForStep(-1), vpWidth / 2, vpHeight / 2);
      }
      return;
    }
    if (event.key === '0' || (event.key === '!' && event.shiftKey)) {
      if (mod || !isActivatableControl(target)) {
        event.preventDefault();
        fitCanvas({animate:true});
      }
      return;
    }
    if (event.key === '1' && !mod && !event.altKey && !isActivatableControl(target)) {
      event.preventDefault();
      syncViewportMetrics();
      fitting = false;
      const wx = (vpWidth / 2 - cam.x) / cam.scale;
      const wy = (vpHeight / 2 - cam.y) / cam.scale;
      flyTo(vpWidth / 2 - wx, vpHeight / 2 - wy, 1, {animate:true});
      return;
    }
    if (mod || event.altKey) return;
    if (target !== viewport && target !== document.body && !viewport.contains(target) && (!isShadow || target !== rootNode.host)) return;
    if (isActivatableControl(target)) return;
    const stepSize = event.shiftKey ? 320 : 120;
    if (event.key === 'ArrowLeft') { event.preventDefault(); springPanBy(stepSize, 0); }
    else if (event.key === 'ArrowRight') { event.preventDefault(); springPanBy(-stepSize, 0); }
    else if (event.key === 'ArrowUp') { event.preventDefault(); springPanBy(0, stepSize); }
    else if (event.key === 'ArrowDown') { event.preventDefault(); springPanBy(0, -stepSize); }
  }, {signal});

  window.addEventListener('keyup', event => {
    if (event.code === 'Space' && spaceHeld) {
      spaceHeld = false;
      viewport.classList.remove('is-space-pan');
    }
  }, {signal});

  // ---------------------------------------------------------------------------
  // Detail Dialog Zoom + Drag-to-Pan
  // ---------------------------------------------------------------------------
  let detailZoom = 1, detailWidth = 0, detailPan = null;
  function cancelDetailPan() {
    if (detailPan && imageFrame.hasPointerCapture(detailPan.id)) {
      try { imageFrame.releasePointerCapture(detailPan.id); } catch {}
    }
    detailPan = null;
    imageFrame.classList.remove('is-panning');
  }
  function resetDetailZoom() {
    cancelDetailPan();
    detailZoom = 1;
    imageFrame.classList.remove('is-zoomed');
    imageFrame.removeAttribute('style');
    fullImage.removeAttribute('style');
  }
  function zoomDetail(next, clientX, clientY) {
    // Cancel any open FLIP animation immediately so pinch starts cleanly at 1:1.
    if (detailFlipActive) {
      for (const anim of imageFrame.getAnimations()) anim.cancel();
      detailFlipActive = false;
    }
    const zoom = clamp(next, 1, 4);
    const before = fullImage.getBoundingClientRect();
    if (!before.width || !before.height) return;
    const px = clamp((clientX - before.left) / before.width, 0, 1);
    const py = clamp((clientY - before.top) / before.height, 0, 1);
    if (detailZoom === 1) {
      detailWidth = before.width;
      imageFrame.style.width = `${imageFrame.clientWidth}px`; imageFrame.style.height = `${imageFrame.clientHeight}px`;
    }
    if (zoom === 1) { resetDetailZoom(); return; }
    detailZoom = zoom;
    imageFrame.classList.add('is-zoomed');
    Object.assign(fullImage.style, {width:`${detailWidth * zoom}px`, height:'auto', maxWidth:'none', maxHeight:'none'});
    const after = fullImage.getBoundingClientRect();
    imageFrame.scrollLeft += after.left + px * after.width - clientX;
    imageFrame.scrollTop += after.top + py * after.height - clientY;
  }
  imageFrame.addEventListener('dblclick', event => {
    if (!dialog.open) return;
    zoomDetail(detailZoom > 1.05 ? 1 : 2, event.clientX, event.clientY);
  });
  // Detail card pointer gesture: pan when zoomed (>1x), or swipe-down-to-dismiss at 1x.
  let detailSwipe = null;
  imageFrame.addEventListener('pointerdown', event => {
    if (!dialog.open || (event.pointerType === 'mouse' && event.button !== 0)) return;
    cancelDetailPan();
    detailSwipe = null;
    if (detailZoom > 1) {
      detailPan = {id:event.pointerId, x:event.clientX, y:event.clientY, left:imageFrame.scrollLeft, top:imageFrame.scrollTop, active:false};
    } else {
      detailSwipe = {id:event.pointerId, startX:event.clientX, startY:event.clientY, dy:0, t0:performance.now(), lastY:event.clientY, lastT:performance.now(), velY:0, active:false};
    }
  });
  imageFrame.addEventListener('pointermove', event => {
    if (detailPan && detailPan.id === event.pointerId) {
      if (event.pointerType === 'mouse' && !(event.buttons & 1)) { cancelDetailPan(); return; }
      if (!detailPan.active && Math.hypot(event.clientX - detailPan.x, event.clientY - detailPan.y) < 3) return;
      detailPan.active = true;
      event.preventDefault();
      try { imageFrame.setPointerCapture(event.pointerId); } catch {}
      imageFrame.classList.add('is-panning');
      imageFrame.scrollLeft = detailPan.left - (event.clientX - detailPan.x);
      imageFrame.scrollTop = detailPan.top - (event.clientY - detailPan.y);
      return;
    }
    if (detailSwipe && detailSwipe.id === event.pointerId) {
      if (event.pointerType === 'mouse' && !(event.buttons & 1)) { detailSwipe = null; imageFrame.style.transform = ''; detailVeil.style.opacity = ''; return; }
      const dy = event.clientY - detailSwipe.startY;
      const dx = event.clientX - detailSwipe.startX;
      if (!detailSwipe.active) {
        if (dy < 8 || Math.abs(dx) > dy) return;
        detailSwipe.active = true;
        try { imageFrame.setPointerCapture(event.pointerId); } catch {}
      }
      event.preventDefault();
      const now = event.timeStamp || performance.now();
      const dt = Math.max(1, now - detailSwipe.lastT);
      detailSwipe.velY = 0.5 * ((event.clientY - detailSwipe.lastY) / dt) + 0.5 * detailSwipe.velY;
      detailSwipe.lastY = event.clientY; detailSwipe.lastT = now;
      detailSwipe.dy = Math.max(0, dy);
      const progress = clamp(detailSwipe.dy / 260, 0, 1);
      const sc = 1 - progress * 0.12;
      imageFrame.style.transform = `translate3d(0, ${detailSwipe.dy}px, 0) scale(${sc})`;
      detailVeil.style.opacity = String(1 - progress * 0.65);
    }
  });
  const endDetailPointer = event => {
    if (detailPan && detailPan.id === event.pointerId) { cancelDetailPan(); return; }
    if (!detailSwipe || detailSwipe.id !== event.pointerId) return;
    const s = detailSwipe;
    detailSwipe = null;
    if (imageFrame.hasPointerCapture(event.pointerId)) { try { imageFrame.releasePointerCapture(event.pointerId); } catch {} }
    if (!s.active) return;
    // Momentum-based dismissal: drag > 90px OR quick downward flick > 0.25 px/ms.
    if (s.dy > 90 || (s.dy > 24 && s.velY > 0.25)) {
      lastDetailRect = imageFrame.getBoundingClientRect();
      imageFrame.style.transform = '';
      detailVeil.style.opacity = '';
      closeDetail();
      return;
    }
    const fromTransform = imageFrame.style.transform || 'translate3d(0, 0, 0) scale(1)';
    const fromOpacity = detailVeil.style.opacity || '1';
    imageFrame.style.transform = '';
    detailVeil.style.opacity = '';
    if (!reducedMotion.matches) {
      imageFrame.animate([{transform:fromTransform}, {transform:'translate3d(0, 0, 0) scale(1)'}], {duration:240, easing:SPRING_SNAPPY});
      detailVeil.animate([{opacity:fromOpacity}, {opacity:'1'}], {duration:180, easing:EASE_OUT});
    }
  };
  imageFrame.addEventListener('pointerup', endDetailPointer);
  imageFrame.addEventListener('pointercancel', endDetailPointer);
  imageFrame.addEventListener('lostpointercapture', endDetailPointer);

  // ---------------------------------------------------------------------------
  // Intelligent Wheel, Trackpad Pan, Detail Rotary Scrub & Pinch-Zoom Engine
  // ---------------------------------------------------------------------------
  function normalizeWheelDelta(event) {
    let dx = event.deltaX, dy = event.deltaY;
    if (event.deltaMode === 1) { dx *= 24; dy *= 24; }
    else if (event.deltaMode === 2) { dx *= vpWidth * 0.85; dy *= vpHeight * 0.85; }
    return [dx, dy];
  }

  function zoomTarget(factor, clientX, clientY, {smooth = false} = {}) {
    const target = dialog.open ? imageFrame : viewport;
    const rect = target.getBoundingClientRect();
    const x = Number.isFinite(clientX) ? clientX : rect.left + rect.width / 2;
    const y = Number.isFinite(clientY) ? clientY : rect.top + rect.height / 2;
    if (dialog.open) { zoomDetail(detailZoom * factor, x, y); return; }
    syncViewportMetrics();
    const sx = x - vpLeft;
    const sy = y - vpTop;
    const base = smooth && motion?.mode === 'spring' && motion.lockAnchor ? Math.exp(motion.targetLogScale) : cam.scale;
    if (smooth) zoomAroundSpring(base * factor, sx, sy);
    else zoomAroundImmediate(cam.scale * factor, sx, sy);
  }

  let gesture = null;
  window.addEventListener('wheel', event => {
    skipActiveThemeTransition();
    const target = event.composedPath?.()[0] || event.target;
    const insideViewer = dialog.open ? dialog.contains(target) : (viewport.contains(target) || root.contains(target));
    if (!standalone && !insideViewer) return;
    if (event.ctrlKey || event.metaKey) {
      event.preventDefault();
      if (gesture) return;
      const [, dy] = normalizeWheelDelta(event);
      const discrete = event.deltaMode !== 0 || (Number.isInteger(event.deltaY) && Math.abs(event.deltaY) >= 50);
      const factor = Math.exp(-clamp(dy, -240, 240) * (discrete ? 0.0025 : 0.008));
      zoomTarget(factor, event.clientX, event.clientY, {smooth:discrete});
      return;
    }
    // While detail is open, scrolling over the left outline (or empty backdrop when not zoomed) spins the focus wheel.
    if (dialog.open) {
      const overWheel = outline.contains(target) || (detailZoom <= 1 && !imageFrame.contains(target));
      if (!overWheel) return;
      event.preventDefault();
      const [, dy] = normalizeWheelDelta(event);
      scrubWheelBy(dy / 46);
      return;
    }
    // Two-finger trackpad scroll / mouse wheel over the canvas pans infinitely.
    if (!viewport.contains(target)) return;
    event.preventDefault();
    syncViewportMetrics();
    stopMotion();
    fitting = false;
    let [dx, dy] = normalizeWheelDelta(event);
    if (event.shiftKey && dx === 0) { dx = dy; dy = 0; }
    const b = cameraBounds(cam.scale);
    const nextX = cam.x - dx;
    const nextY = cam.y - dy;
    cam.x = nextX < b.minX ? cam.x - dx * 0.25 : nextX > b.maxX ? cam.x - dx * 0.25 : nextX;
    cam.y = nextY < b.minY ? cam.y - dy * 0.25 : nextY > b.maxY ? cam.y - dy * 0.25 : nextY;
    cam.x = clamp(cam.x, b.minX - vpWidth * 0.35, b.maxX + vpWidth * 0.35);
    cam.y = clamp(cam.y, b.minY - vpHeight * 0.35, b.maxY + vpHeight * 0.35);
    commitCamera(false);
    scheduleWheelSettle();
  }, {passive:false, signal});

  // Safari reports trackpad pinch as gesture events rather than Ctrl + wheel.
  for (const type of ['gesturestart', 'gesturechange', 'gestureend']) window.addEventListener(type, event => {
    const target = event.composedPath?.()[0] || event.target;
    if (!standalone && !(dialog.open ? dialog.contains(target) : root.contains(target))) return;
    event.preventDefault();
    if (type === 'gestureend') gesture = null;
    else if (type === 'gesturestart') gesture = {open:dialog.open, scale:1};
    else if (gesture?.open === dialog.open) { zoomTarget(event.scale / gesture.scale, event.clientX, event.clientY); gesture.scale = event.scale; }
  }, {passive:false, signal});

  if (syncUrl) window.addEventListener('popstate', () => { applyLocation(); settleHistory(); }, {signal});
  rebuildView(); render();
  if (syncUrl) applyLocation(true);
  trackInitialLoad();

  function destroy() {
    ac.abort();
    stopMotion();
    stopWheelMotion();
    clearFlipGhost();
    clearTimeout(settleTimer);
    clearTimeout(initialLoadCapTimer);
    skipActiveThemeTransition();
    cancelWarmup();
    for (const rec of decodedCache.values()) rec.bitmap?.close?.();
    decodedCache.clear();
    delete themeHost.dataset.themeSwitching;
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    for (const obs of observers) obs.disconnect();
    observers.length = 0;
    if (dialog.open) dialog.close();
    dialog.remove();
    paletteOverlay.remove();
    root.replaceChildren();
    root.classList.remove('ujr-root', 'is-embedded', 'is-loading');
  }

  return {
    destroy,
    setTheme: (next, opts) => setTheme(next, opts),
    getTheme: () => theme,
    fit: opts => fitCanvas(opts),
    focusNode: (id, opts) => { const n = resolveNode(id); if (n) locateNode(n, opts); },
    openDetail: (id, opts) => { const n = resolveNode(id); if (n?.kind === 'screen') showDetail(n, triggerFor(n), opts); },
    closeDetail: opts => closeDetail(opts),
    expandBranch: id => { const b = (data.branches || []).find(item => item.id === id); if (b) toggleBranch(b, true); },
    collapseBranch: id => { const b = (data.branches || []).find(item => item.id === id); if (b) toggleBranch(b, false); },
    openPalette: () => openPalette(),
    addPaletteAction: action => { if (action && typeof action.label === 'string' && typeof action.run === 'function') extraActions.push(action); },
  };
}

  mountJourney(document.getElementById('journey'), window.JOURNEY, { standalone: true });
})();
