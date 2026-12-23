module Main where

pong :: Int -> Int -> Int
pong a _ = a

infixl 6 text as +++

text a b = "a"
  where
  ignored = call a

call n = pong (n +++ n) 0

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

make a b = identities
  where
  ignored = apply a

infixl 6 make as <+>

apply n = (n <+> n).run 1

outside = (1 <+> 2).run "text"
