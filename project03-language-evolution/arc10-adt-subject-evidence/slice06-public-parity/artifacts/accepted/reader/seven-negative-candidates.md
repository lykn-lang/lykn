# S06 candidate negative specimens

```lisp,compile-fail
(type Delivery
  (Collected :string parcel-code)
  (Shipped :string parcel-code))
(bind parcel-code "PKG-2048"
      original (Delivery:Shipped parcel-code)
      named original)
(bind label
  (match named
    ((Delivery:Shipped code) (template "Shipped: " code))))
```

```lisp,compile-fail
(type Delivery
  (Collected :string parcel-code)
  (Shipped :string parcel-code))
(bind parcel-code "PKG-2048"
      original (Delivery:Collected parcel-code)
      named original)
(bind label
  (match named
    ((Delivery:Shipped code) code)))
```

```lisp,compile-fail
(type Reading (Value :number amount) Missing)
(bind family Reading
      none family:Missing
      reading none)
(bind label
  (match reading
    (Reading:Missing "no reading")))
```

```lisp,compile-fail
(type Reading (Value :number amount) Missing)
(type Record (Value :string id) Missing)
(bind record-end Record:Missing)
(match record-end
  (Reading:Missing "not a Reading")
  (_ "fallback"))
```

```lisp,compile-fail
(type Delivery
  (Collected :string parcel-code)
  (Shipped :string parcel-code)
  Waiting)
(bind selected
  (if true
    (Delivery:Shipped "PKG-2048")
    Delivery:Waiting))
(bind label
  (match selected
    ((Delivery:Shipped code) (template "Shipped: " code))))
```

```lisp,compile-fail
(type Delivery
  (Collected :string parcel-code)
  (Shipped :string parcel-code)
  Waiting)
(func describe :args (:boolean ship-now) :returns :string :body
  (bind selected
    (if ship-now
      (Delivery:Shipped "PKG-2048")
      (throw (new Error "shipment stopped"))))
  (bind label
    (match selected
      ((Delivery:Shipped code) code)))
  label)
```

```lisp,compile-fail
(type Reading (Value :number amount) Missing)
(bind fresh (Reading:Value 41))
(match fresh
  ((Reading:Value amount) amount))
```
