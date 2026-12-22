module Main where

import Prelude

import Data.Array as Array
import Effect (Effect)
import Effect.Console (logShow)
import Foreign.Object as Object
import Record as Record
import Record.Builder as Builder
import Record.Unsafe (unsafeDelete, unsafeSet)
import Type.Proxy (Proxy(..))

type Style = { width :: Int, display :: Int, margin :: Int }

keys :: Style -> Array String
keys style = Object.keys (Object.fromHomogeneous style)

entries :: Style -> Array String
entries style = Object.toArrayWithKey (\key value -> key <> "=" <> show value) (Object.fromHomogeneous style)

widthFirst :: Int -> Style
widthFirst size = { width: size, display: size + 1, margin: size + 2 }

marginFirst :: Int -> Style
marginFirst size = { margin: size + 2, display: size + 1, width: size }

functions :: (Int -> Int) -> Array Int
functions step = Object.values (map (_ $ 10) (Object.fromHomogeneous { zeta: step, alpha: \value -> value * 2 }))

swapped :: (Int -> Int) -> Array Int
swapped step = Object.values (map (_ $ 10) (Object.fromHomogeneous { alpha: \value -> value * 2, zeta: step }))

main :: Effect Unit
main = do
  logShow (keys { width: 1, display: 2, margin: 3 })
  logShow (keys { margin: 3, display: 2, width: 1 })
  logShow (entries (widthFirst 1))
  logShow (entries (marginFirst 1))
  logShow (map entries (Array.mapWithIndex (\index style -> style { display = index }) [ widthFirst 4, marginFirst 4 ]))
  logShow (functions (_ + 1))
  logShow (swapped (_ + 1))
  logShow (widthFirst 1 == marginFirst 1)
  logShow (marginFirst 1)

  let start = { second: 2, first: 1 }
  logShow (Object.keys (Object.fromHomogeneous (Record.insert (Proxy :: Proxy "added") 3 start)))
  logShow (Object.keys (Object.fromHomogeneous (Record.delete (Proxy :: Proxy "second") { third: 3, second: 2, first: 1 })))
  logShow (Object.keys (Object.fromHomogeneous (Record.rename (Proxy :: Proxy "second") (Proxy :: Proxy "renamed") start)))
  logShow (Object.keys (Object.fromHomogeneous (Record.set (Proxy :: Proxy "second") 9 start)))
  logShow (entriesOf (Object.fromHomogeneous (Record.merge { zero: 0, first: 10 } start)))
  logShow (Object.keys (Object.fromHomogeneous (Builder.build (Builder.insert (Proxy :: Proxy "after") 1 >>> Builder.insert (Proxy :: Proxy "aback") 2) start)))
  logShow (keys (unsafeSet "width" 7 (unsafeDelete "width" (widthFirst 1) :: Style)))
  logShow (Object.keys (Object.fromHomogeneous { "10": 1, name: 2, "2": 3 }))
  where
  entriesOf = Object.toArrayWithKey \key value -> key <> "=" <> show value
