// Added to en.js by try-linux.sh: converts what the app was given and writes the result to the log.
;(async () => {
  const wait = ms => new Promise(r => setTimeout(r, ms));
  await wait(1000);
  while (!SOURCES.length || S.left) await wait(200);
  if ($('#first').open) { setLang('en'); $('#first').close(); }
  const picture1 = await new Promise(r => { const i = new Image; i.onload = () => r(i.naturalWidth); i.onerror = () => r(0); i.src = picture(src(), 1); });
  S.v.codec = 'svt_av1'; S.v.rf = 30; S.v.speed = 10; render();
  addJobs(S.picked, true);
  await startEncode();
  while (S.enc) await wait(200);
  log('TRIAL ' + JSON.stringify({ picture: picture1, encoders: PC.encoders.length, jobs: S.q.map(j => [j.status, j.err || j.out]) }));
})().catch(e => log('TRIAL failed: ' + (e.stack || e)));
