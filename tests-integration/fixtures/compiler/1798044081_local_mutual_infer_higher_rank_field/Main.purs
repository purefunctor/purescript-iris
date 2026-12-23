module Main where

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

outer flag = if (make flag).run true then call flag else 0
  where
  make n = identities
    where
    ignored = call n

  call n = (make n).run 1
