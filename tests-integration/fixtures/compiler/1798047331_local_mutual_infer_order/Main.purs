module Main where

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

makeFirst unit = make
  where
  make n = [ identities ]
    where
    ignored = \_ -> call n

  call n = case make n of
    [ record ] -> record.run 1
    _ -> 0

callFirst unit = make
  where
  call n = case make n of
    [ record ] -> record.run 1
    _ -> 0

  make n = [ identities ]
    where
    ignored = \_ -> call n

annotated unit = link boxed
  where
  start :: Int -> Boolean
  start _ = link boxed

  link box = if start 0 then true else use box

  use box = if link box then (unbox box).run true else (unbox box).run false
