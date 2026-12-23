import * as THREE from "three";

/**
 * Binary Specimen — an emerald wireframe sphere representing a Windows binary
 * under static forensic inspection. Procedural (no photographic texture), so
 * it blends into the page background with no bounding box.
 *
 * Motion budget (all transform-only, runs in one rAF loop):
 *   - float:   group.position.y sine wave, slow and continuous
 *   - rotate:  constant Y spin + gentle X wobble (true 3D, not a rotated image)
 *   - parallax: camera offset driven by the shared --par-x/--par-y CSS vars
 *
 * The loop pauses when the hero leaves the viewport and the whole scene is
 * disposable on unmount.
 */

export interface SpecimenHandle {
  /** External parallax input, written each frame by the host component. */
  setParallax: (x: number, y: number) => void;
  dispose: () => void;
}

const EMERALD = 0x36c98f;
const CYAN = 0x65b8c5;
const BG = 0x080d0b;

function buildSphere(): THREE.Group {
  const group = new THREE.Group();

  // Outer organic wireframe shell.
  const outerGeo = new THREE.IcosahedronGeometry(1.35, 3);
  const wire = new THREE.WireframeGeometry(outerGeo);
  const shell = new THREE.LineSegments(
    wire,
    new THREE.LineBasicMaterial({
      color: EMERALD,
      transparent: true,
      opacity: 0.5,
    }),
  );
  group.add(shell);
  outerGeo.dispose();

  // Two inner shells, slightly smaller and rotated — hollow, layered depth.
  const innerGeo = new THREE.IcosahedronGeometry(0.92, 2);
  const inner = new THREE.LineSegments(
    new THREE.WireframeGeometry(innerGeo),
    new THREE.LineBasicMaterial({
      color: EMERALD,
      transparent: true,
      opacity: 0.34,
    }),
  );
  inner.rotation.set(0.4, 0.9, 0.2);
  group.add(inner);
  innerGeo.dispose();

  const coreGeo = new THREE.IcosahedronGeometry(0.5, 1);
  const core = new THREE.LineSegments(
    new THREE.WireframeGeometry(coreGeo),
    new THREE.LineBasicMaterial({
      color: CYAN,
      transparent: true,
      opacity: 0.35,
    }),
  );
  core.rotation.set(-0.3, 0.2, 0.6);
  group.add(core);
  coreGeo.dispose();

  // Surface points — the fine sparkle visible in the reference design.
  const pointGeo = new THREE.IcosahedronGeometry(1.35, 4);
  const points = new THREE.Points(
    pointGeo,
    new THREE.PointsMaterial({
      color: EMERALD,
      size: 0.026,
      transparent: true,
      opacity: 1,
      sizeAttenuation: true,
    }),
  );
  group.add(points);

  // Ambient drift field: sparse points floating around the specimen.
  const COUNT = 260;
  const positions = new Float32Array(COUNT * 3);
  for (let i = 0; i < COUNT; i++) {
    // Even-ish distribution on a spherical shell between r=1.7 and r=3.0.
    const u = Math.random() * 2 - 1;
    const theta = Math.random() * Math.PI * 2;
    const r = 1.7 + Math.random() * 1.3;
    const s = Math.sqrt(1 - u * u);
    positions[i * 3] = r * s * Math.cos(theta);
    positions[i * 3 + 1] = r * u;
    positions[i * 3 + 2] = r * s * Math.sin(theta);
  }
  const fieldGeo = new THREE.BufferGeometry();
  fieldGeo.setAttribute("position", new THREE.BufferAttribute(positions, 3));
  const field = new THREE.Points(
    fieldGeo,
    new THREE.PointsMaterial({
      color: CYAN,
      size: 0.018,
      transparent: true,
      opacity: 0.5,
      sizeAttenuation: true,
    }),
  );
  group.add(field);

  return group;
}

export function createSpecimenScene(canvas: HTMLCanvasElement): SpecimenHandle {
  const renderer = new THREE.WebGLRenderer({
    canvas,
    alpha: true,
    antialias: true,
    powerPreference: "low-power",
  });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.setClearColor(BG, 0);

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(42, 1, 0.1, 100);
  camera.position.set(0, 0, 5.2);

  const specimen = buildSphere();
  scene.add(specimen);

  let parX = 0;
  let parY = 0;
  let targetParX = 0;
  let targetParY = 0;

  const setSize = () => {
    const width = canvas.clientWidth || 1;
    const height = canvas.clientHeight || 1;
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    // Full-bleed layout: on wide viewports sit the specimen in the right half
    // (text owns the left), on narrow ones center it and shrink slightly.
    const wide = width >= 1024;
    specimen.position.x = wide ? 1.15 : 0;
    specimen.scale.setScalar(wide ? 1.18 : 0.92);
  };
  setSize();

  const resizeObserver = new ResizeObserver(setSize);
  resizeObserver.observe(canvas);

  let raf = 0;
  let running = true;
  let start = performance.now();

  const frame = (now: number) => {
    if (!running) return;
    const t = (now - start) / 1000;

    // Smoothly approach parallax target (critically damped-ish).
    parX += (targetParX - parX) * 0.06;
    parY += (targetParY - parY) * 0.06;

    // Float: slow vertical sine, ±0.09 units.
    specimen.position.y = Math.sin(t * 0.45) * 0.09;

    // Rotation: constant Y spin + gentle X/Z wobble on separate periods.
    specimen.rotation.y = t * 0.12;
    specimen.rotation.x = Math.sin(t * 0.22) * 0.16;
    specimen.rotation.z = Math.cos(t * 0.17) * 0.08;

    // Camera parallax — constrained, smooth.
    camera.position.x = parX;
    camera.position.y = parY;
    camera.lookAt(0, 0, 0);

    renderer.render(scene, camera);
    raf = requestAnimationFrame(frame);
  };

  const startLoop = () => {
    if (running && raf === 0) {
      start = performance.now() - (performance.now() - start); // keep phase
      raf = requestAnimationFrame(frame);
    }
  };
  const stopLoop = () => {
    if (raf !== 0) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
  };

  // Pause when the hero is off-screen.
  const intersection = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          running = true;
          startLoop();
        } else {
          running = false;
          stopLoop();
        }
      }
    },
    { threshold: 0.01 },
  );
  intersection.observe(canvas);

  // First frame immediately so there is never a blank canvas.
  renderer.render(scene, camera);
  raf = requestAnimationFrame(frame);

  return {
    setParallax(x, y) {
      // ±0.55 world units max — subtle, constrained.
      targetParX = x * 0.55;
      targetParY = y * 0.55;
    },
    dispose() {
      running = false;
      stopLoop();
      intersection.disconnect();
      resizeObserver.disconnect();
      scene.traverse((object) => {
        if (object instanceof THREE.LineSegments || object instanceof THREE.Points) {
          object.geometry.dispose();
          const material = object.material;
          if (Array.isArray(material)) material.forEach((m) => m.dispose());
          else material.dispose();
        }
      });
      renderer.dispose();
    },
  };
}
