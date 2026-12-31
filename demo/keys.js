function readCart() {
  const saved = localStorage.getItem("saved_cart") ?? localStorage.getItem("savedCart")
  return JSON.parse(saved ?? "[]")
}

function readSession() {
  return localStorage.getItem("shop_session") ?? localStorage.getItem("shopSession")
}
