(() => {
  const films = [...document.querySelectorAll(".film video")];
  if (!films.length) return;
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const seen = new Set();
  let stopped = calm.matches || Boolean(navigator.connection?.saveData);

  const draw = () => {
    for (const film of films) {
      if (stopped || !seen.has(film)) film.pause();
      else film.play().catch(() => {});
      const button = film.closest("figure").querySelector("button");
      button.setAttribute("aria-label", stopped ? "Play the films" : "Pause the films");
      button.classList.toggle("stopped", stopped);
    }
  };

  for (const film of films) {
    const button = document.createElement("button");
    button.type = "button";
    button.onclick = () => {
      stopped = !stopped;
      draw();
    };
    film.closest("figure").querySelector("figcaption").append(button);
    film.onplaying = () => film.classList.add("on");
  }

  const watch = new IntersectionObserver(
    (all) => {
      for (const { target, isIntersecting } of all) seen[isIntersecting ? "add" : "delete"](target);
      draw();
    },
    { rootMargin: "120px 0px" },
  );
  films.forEach((film) => watch.observe(film));
  calm.onchange = () => {
    stopped = calm.matches;
    draw();
  };
  draw();
})();
