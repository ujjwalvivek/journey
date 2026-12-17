// Journey docs: the page furniture that mdBook's book.js used to handle, for this template.
(function () {
    "use strict";
    var root = document.documentElement;
    var body = document.body;

    // Dark (foundry) or light (manual), remembered between visits.
    var themeSwitch = document.getElementById("theme-switch");
    function currentTheme() { return root.classList.contains("manual") ? "manual" : "foundry"; }
    function setTheme(theme) {
        root.classList.remove("foundry", "manual");
        root.classList.add(theme);
        try { localStorage.setItem("journey-theme", theme); } catch (e) { }
        if (themeSwitch) {
            themeSwitch.setAttribute("aria-label", theme === "foundry" ? "Switch to the light page" : "Switch to the dark page");
        }
    }
    if (themeSwitch) {
        setTheme(currentTheme());
        themeSwitch.addEventListener("click", function () {
            setTheme(currentTheme() === "foundry" ? "manual" : "foundry");
        });
    }

    // Chapters: fix links on nested pages and light up the page we are on.
    var rail = document.getElementById("rail");
    var links = rail ? Array.prototype.slice.call(rail.querySelectorAll("a[href]")) : [];
    var here = location.pathname.split("/").pop() || "index.html";
    if (here === "index.html" && links.length) { here = links[0].getAttribute("href"); }
    var active = null;
    links.forEach(function (a) {
        var href = a.getAttribute("href");
        if (path_to_root && !/^([a-z]+:|\/|#)/i.test(href)) { a.setAttribute("href", path_to_root + href); }
        if (href.split("#")[0] === here.replace(/^.*\//, "")) { active = a; }
    });
    if (active) {
        active.classList.add("active");
        active.setAttribute("aria-current", "page");
    }

    // The line above the title: which part of the book, and how far down.
    var kicker = document.getElementById("kicker");
    if (kicker && active) {
        var part = "";
        var item = active.closest("li");
        while (item) {
            item = item.previousElementSibling;
            if (item && item.classList.contains("part-title")) { part = item.textContent.trim(); break; }
        }
        var n = links.indexOf(active) + 1;
        kicker.textContent = (part ? part + " / " : "") + (n === 1 ? "Start here" : "Page " + n + " of " + links.length);
    }

    // Phone: the chapters slide in from the left.
    var railToggle = document.getElementById("rail-toggle");
    function setRail(open) {
        body.classList.toggle("rail-open", open);
        if (railToggle) { railToggle.setAttribute("aria-expanded", open ? "true" : "false"); }
    }
    if (railToggle) {
        railToggle.addEventListener("click", function (e) {
            e.stopPropagation();
            setRail(!body.classList.contains("rail-open"));
        });
        document.addEventListener("click", function (e) {
            if (body.classList.contains("rail-open") && rail && !rail.contains(e.target)) { setRail(false); }
        });
    }

    // Code: highlighting and a copy button.
    if (window.hljs) {
        document.querySelectorAll("main pre code").forEach(function (block) {
            if (/\blanguage-(?!text\b|plain\b)/.test(block.className)) {
                hljs.highlightBlock(block);
            }
            block.classList.add("hljs");
        });
    }
    document.querySelectorAll("main pre > code, main pre > pre > code").forEach(function (block) {
        var pre = block.parentElement;
        while (pre.parentElement && pre.parentElement.tagName === "PRE") { pre = pre.parentElement; }
        if (pre.querySelector(".copy")) { return; }
        var button = document.createElement("button");
        button.type = "button";
        button.className = "copy";
        button.textContent = "Copy";
        button.setAttribute("aria-label", "Copy this code");
        button.addEventListener("click", function () {
            var clone = block.cloneNode(true);
            clone.querySelectorAll(".boring").forEach(function (b) { b.remove(); });
            var text = clone.textContent;
            var done = function () {
                button.textContent = "Copied";
                button.classList.add("done");
                setTimeout(function () { button.textContent = "Copy"; button.classList.remove("done"); }, 1400);
            };
            if (navigator.clipboard) { navigator.clipboard.writeText(text).then(done, function () { }); }
        });
        pre.appendChild(button);
    });

    // On this page: the h2 and h3 sections, with the one you are reading lit.
    var outline = document.getElementById("outline");
    var heads = Array.prototype.slice.call(document.querySelectorAll("main h2[id], main h3[id]"));
    if (outline && heads.length > 1) {
        outline.parentElement.classList.add("has-items");
        var map = {};
        heads.forEach(function (h) {
            var li = document.createElement("li");
            if (h.tagName === "H3") { li.className = "sub"; }
            var a = document.createElement("a");
            a.href = "#" + h.id;
            a.textContent = h.textContent.trim();
            li.appendChild(a);
            outline.appendChild(li);
            map[h.id] = a;
        });
        var lit = null;
        var light = function () {
            var line = 120;
            var current = heads[0];
            for (var i = 0; i < heads.length; i++) {
                if (heads[i].getBoundingClientRect().top - line <= 0) { current = heads[i]; } else { break; }
            }
            var a = map[current.id];
            if (a !== lit) {
                if (lit) { lit.classList.remove("here"); }
                a.classList.add("here");
                lit = a;
                var box = outline.parentElement;
                if (a.offsetTop < box.scrollTop || a.offsetTop > box.scrollTop + box.clientHeight - 40) {
                    box.scrollTop = a.offsetTop - box.clientHeight / 2;
                }
            }
        };
        var ticking = false;
        window.addEventListener("scroll", function () {
            if (!ticking) { ticking = true; requestAnimationFrame(function () { ticking = false; light(); }); }
        }, { passive: true });
        light();
    }

    // Keys: left and right arrows turn the page, Escape closes the chapters.
    document.addEventListener("keydown", function (e) {
        if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) { return; }
        var t = e.target;
        if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable)) { return; }
        var search = document.getElementById("search-wrapper");
        if (search && !search.classList.contains("hidden")) { return; }
        if (e.key === "Escape") { setRail(false); return; }
        var rel = e.key === "ArrowLeft" ? "prev" : e.key === "ArrowRight" ? "next" : null;
        if (!rel) { return; }
        var link = document.querySelector('.turn a[rel~="' + rel + '"]');
        if (link) { e.preventDefault(); location.href = link.href; }
    });

    // Search: a click outside the box closes it.
    var wrapper = document.getElementById("search-wrapper");
    var toggle = document.getElementById("search-toggle");
    if (wrapper && toggle) {
        wrapper.addEventListener("click", function (e) {
            if (e.target === wrapper) { toggle.click(); }
        });
    }
})();
