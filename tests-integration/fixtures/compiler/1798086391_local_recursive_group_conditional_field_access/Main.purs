module Main where

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

keep :: forall a b. a -> b -> a
keep value _ = value

inferred _ = 1
  where
  runner record = keep ((if true then record else identities).run 1) (\_ -> caller 1)
  caller count = keep 1 (\_ -> (runner (case 1 of
    _ | Box record <- (Box { run: \value -> value }) -> record
      | true -> identities)))

signed _ = 1
  where
  runner :: { run :: Int -> Int } -> Int
  runner record = keep ((if true then record else identities).run 1) (\_ -> caller 1)
  caller count = keep 1 (\_ -> (runner (case 1 of
    _ | Box record <- (Box { run: \value -> value }) -> record
      | true -> identities)))
