(function () {
  const url = "/_dev/reload";
  let everConnected = false; // survives across our own reconnect attempts
  let delay = 500;

  function connect() {
    const src = new EventSource(url);
    let settled = false;

    function retry() {
      if (settled) return;
      settled = true;
      src.close(); // required after fail-the-connection
      setTimeout(connect, delay); // keep trying, forever
      delay = Math.min(delay * 1.5, 5000); // back off, don't hammer the proxy
    }

    src.onopen = () => {
      if (everConnected) {
        location.reload();
        return;
      }
      everConnected = true;
      delay = 500; // reset only after a real connection
    };

    src.onerror = retry; // fires for both CLOSED and CONNECTING
  }

  connect();
})();
