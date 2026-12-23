module Main where

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

outer flag = if (make flag).run true then use flag else 0
  where
  make n = identities
    where
    ignored = use n

  use n = (make n).run 1
