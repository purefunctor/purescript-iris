module Main where

import Prelude

import Partial.Unsafe (unsafeCrashWith)

lastWins :: Int
lastWins = { label: 1, label: 2 }.label

earlierCrash :: Unit -> Int
earlierCrash _ = { label: unsafeCrashWith "earlier duplicate" :: Int, label: 2 }.label
