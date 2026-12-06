//! Expectations from `src/app/api/init/route.js`.

use api_init::{initialized_body, initialized_status};

#[test]
fn init_response_shape() {
    // route.js:3: new Response("Initialized", { status: 200 })
    assert_eq!(initialized_body(), "Initialized");
    assert_eq!(initialized_status(), 200);
}
