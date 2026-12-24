module Main where

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

keep :: String -> Box { run :: forall a. a -> a }
keep text = boxed
  where
  narrow = \_ -> (unbox (make text boxed)).run text
  wide = \_ -> make text (make text boxed)

make text box = box
  where
  ignored = \_ -> keep text

siblings = \pass ->
  let
    narrow = (unbox (pass boxed)).run 1
    wide = pass (pass boxed)
  in
    wide

dependent = \pass ->
  let
    alpha = 1
    narrow = (unbox (pass boxed)).run alpha
    base = pass (pass boxed)
  in
    base
