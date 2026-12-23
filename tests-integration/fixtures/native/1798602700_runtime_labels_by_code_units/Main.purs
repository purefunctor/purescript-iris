module Main where

import Prelude

import Data.Foldable (for_)
import Effect (Effect)
import Effect.Console (log)
import Record.Unsafe (unsafeGet, unsafeHas, unsafeSet)

loneSurrogates :: Record ()
loneSurrogates = unsafeSet "\xD800" 1 (unsafeSet "\xDC00" 2 {})

nonAscii :: { "π" :: Int, "😀" :: Int }
nonAscii = { "π": 3, "😀": 4 }

main :: Effect Unit
main = do
  log (show (unsafeGet "\xD800" loneSurrogates :: Int))
  log (show (unsafeGet "\xDC00" loneSurrogates :: Int))
  log (show (unsafeHas "\xD801" loneSurrogates))
  for_ [ "π", "😀" ] \key -> log (show (unsafeGet key nonAscii :: Int))
