(() => {
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const seen = new Set();
  let stopped = calm.matches || Boolean(navigator.connection?.saveData);
  const films = [...document.querySelectorAll(".film video")];
  const buttons = [...document.querySelectorAll("[data-pause]")];

  const draw = () => {
    for (const film of films) {
      const panel = film.closest("[role=tabpanel]");
      if (stopped || !seen.has(film) || (panel && !panel.classList.contains("on"))) film.pause();
      else film.play().catch(() => {});
    }
    for (const button of buttons) {
      button.hidden = false;
      button.setAttribute("aria-label", stopped ? "Play the films" : "Pause the films");
      button.classList.toggle("stopped", stopped);
    }
  };

  for (const button of buttons) {
    button.onclick = () => {
      stopped = !stopped;
      draw();
    };
  }

  for (const group of document.querySelectorAll("[data-group]")) {
    const tabs = [...group.querySelectorAll("[role=tab]")];
    const panelOf = (tab) => document.getElementById(tab.getAttribute("aria-controls"));
    const choose = (tab) => {
      for (const other of tabs) {
        const on = other === tab;
        other.setAttribute("aria-selected", on);
        other.tabIndex = on ? 0 : -1;
        other.parentElement.classList.toggle("on", on);
        const panel = panelOf(other);
        if (!on && panel.classList.contains("on")) panel.classList.add("was");
        panel.classList.toggle("on", on);
      }
      const row = tab.closest("[role=tablist]");
      if (row.scrollWidth > row.clientWidth) {
        row.scrollTo({ left: tab.offsetLeft - 20, behavior: calm.matches ? "auto" : "smooth" });
      }
      const film = panelOf(tab).querySelector("video");
      if (film) film.currentTime = 0;
      draw();
    };
    tabs.forEach((tab, at) => {
      tab.onclick = () => choose(tab);
      tab.onpointerenter = tab.onfocus = () => {
        for (const picture of panelOf(tab).querySelectorAll("img")) picture.loading = "eager";
      };
      tab.onkeydown = (event) => {
        const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
        if (!step) return;
        event.preventDefault();
        const next = tabs[(at + step + tabs.length) % tabs.length];
        choose(next);
        next.focus({ preventScroll: true });
      };
    });
    choose(tabs[0]);
  }

  for (const film of films) {
    film.onplaying = () => film.classList.add("on");
    film.ontimeupdate = () => {
      const panel = film.closest("[role=tabpanel]");
      const tab = panel && document.querySelector(`[aria-controls="${panel.id}"]`);
      if (tab && film.duration) tab.style.setProperty("--done", film.currentTime / film.duration);
    };
  }

  const watch = new IntersectionObserver((all) => {
    for (const { target, isIntersecting } of all) seen[isIntersecting ? "add" : "delete"](target);
    draw();
  });
  films.forEach((film) => watch.observe(film));
  calm.onchange = () => {
    stopped = calm.matches;
    draw();
  };
  const top = document.querySelector(".top");
  const scrolled = () => top.classList.toggle("moved", scrollY > 8);
  addEventListener("scroll", scrolled, { passive: true });
  scrolled();
  draw();
})();
