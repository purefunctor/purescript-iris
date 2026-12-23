module Main where

import Library (Proxy(..), Tagged(..))

complete :: Tagged Boolean "label" -> Int
complete (Tagged true _) = 0
complete (Tagged false Proxy) = 1
complete Untagged = 2

missingField :: Tagged Boolean "label" -> Int
missingField (Tagged true _) = 0
missingField Untagged = 1

missingConstructor :: Tagged Boolean "label" -> Int
missingConstructor Untagged = 0
