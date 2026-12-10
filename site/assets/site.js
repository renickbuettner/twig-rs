// Progressive enhancement only: every page is fully usable without this file.
(() => {
  const root = document.documentElement;
  const systemDark = window.matchMedia('(prefers-color-scheme: dark)');

  // Theme toggle: the system preference is the default; a click stores an explicit choice.
  const toggle = document.querySelector('.theme-toggle');
  const isDark = () => (root.dataset.theme ? root.dataset.theme === 'dark' : systemDark.matches);
  const syncToggle = () => {
    if (!toggle) return;
    const dark = isDark();
    toggle.setAttribute('aria-pressed', String(dark));
  };
  toggle?.addEventListener('click', () => {
    const next = isDark() ? 'light' : 'dark';
    root.dataset.theme = next;
    try { localStorage.setItem('theme', next); } catch (e) { /* private mode */ }
    syncToggle();
  });
  systemDark.addEventListener('change', syncToggle);
  syncToggle();

  // Mobile navigation disclosure.
  const navToggle = document.querySelector('.nav-toggle');
  const nav = document.getElementById('site-nav');
  const setOpen = (open) => {
    nav.classList.toggle('is-open', open);
    navToggle.setAttribute('aria-expanded', String(open));
  };
  navToggle?.addEventListener('click', () => setOpen(!nav.classList.contains('is-open')));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && nav?.classList.contains('is-open')) {
      setOpen(false);
      navToggle.focus();
    }
  });

  // Language menu: close on Escape and on a click or focus outside it.
  const lang = document.querySelector('.lang');
  if (lang) {
    const close = (refocus) => {
      if (!lang.open) return;
      lang.open = false;
      if (refocus) lang.querySelector('summary').focus();
    };
    document.addEventListener('pointerdown', (event) => { if (!lang.contains(event.target)) close(false); });
    // Not `focusout` on the menu: Safari does not focus links on click, so it reports
    // relatedTarget = null on mousedown and the menu would close before the click lands.
    document.addEventListener('focusin', (event) => { if (!lang.contains(event.target)) close(false); });
    lang.addEventListener('keydown', (event) => { if (event.key === 'Escape') close(true); });
  }

  // Highlight the tag currently in view in the "On this page" list.
  const tocLinks = new Map(
    [...document.querySelectorAll('.toc a[href^="#tag-"]')].map((a) => [a.getAttribute('href').slice(1), a]),
  );
  if (tocLinks.size && 'IntersectionObserver' in window) {
    let current;
    const observer = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        current?.removeAttribute('aria-current');
        current = tocLinks.get(entry.target.id);
        current?.setAttribute('aria-current', 'true');
      }
    }, { rootMargin: '-20% 0px -70% 0px' });
    tocLinks.forEach((_, id) => { const el = document.getElementById(id); if (el) observer.observe(el); });
  }
})();
