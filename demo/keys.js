function readCart() {
  return JSON.parse(localStorage.getItem("saved_cart") ?? "[]")
}

function readSession() {
  return localStorage.getItem("shop_session")
}
