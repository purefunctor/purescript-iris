module Main where

pong :: Int -> Int -> Int
pong a _ = a

infixl 6 label as |>

label a b = "a"
  where
  ignored = number a

number n = pong (n |> n) 0

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

make a b = identities
  where
  ignored = use a

infixl 6 make as ~>

use n = (n ~> n).run 1

outside = (1 ~> 2).run "text"
