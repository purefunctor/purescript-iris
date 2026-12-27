module Main where

import Prelude

import Partial.Unsafe (unsafeCrashWith)

lastWins :: Int
lastWins = { label: 1, label: 2 }.label

updated :: Int -> Int
updated x = ({ label: 1, label: 2 } { label = x }).label

updatedLiteral :: Int
updatedLiteral = ({ label: 1, label: 2 } { label = 3 }).label

earlierCrash :: Unit -> Int
earlierCrash _ = { label: unsafeCrashWith "earlier duplicate" :: Int, label: 2 }.label

updatedCrash :: Unit -> Int
updatedCrash _ = ({ label: 1, label: unsafeCrashWith "overwritten" :: Int } { label = 3 }).label
