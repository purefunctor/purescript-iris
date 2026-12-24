module Main where

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

make n = identities
  where
  ignored = use n

use n = (make n).run 1

text = (make 1).run "text"
