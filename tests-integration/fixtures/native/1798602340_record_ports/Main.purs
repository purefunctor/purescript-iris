-- @inline Data.Show.showIntImpl never
module Main where

import Prelude

import Data.Array as Array
import Effect (Effect)
import Effect.Console (log)
import Record as Record
import Record.Builder as Builder
import Record.Unsafe.Union (unsafeUnion)
import Type.Proxy (Proxy(..))

built :: Int -> { a :: Int, b :: String, d :: Boolean }
built start = Builder.build
  ( Builder.insert (Proxy :: Proxy "b") "bee"
      >>> Builder.modify (Proxy :: Proxy "a") (_ * 10)
      >>> Builder.delete (Proxy :: Proxy "c")
      >>> Builder.rename (Proxy :: Proxy "e") (Proxy :: Proxy "d")
  )
  { a: start, c: "sea", e: start > 4 }

merged :: { x :: Int, y :: String, z :: Number }
merged = Builder.build (Builder.merge { y: "why", z: 2.5 }) { x: 1 }

unioned :: { a :: Int, b :: Int, c :: Int }
unioned = Builder.build (Builder.union { c: 1 }) { a: 2, b: 3 }

main :: Effect Unit
main = do
  log (show (map built [ 4, 5 ]))
  let builders = [ Builder.insert (Proxy :: Proxy "y") 1, Builder.insert (Proxy :: Proxy "y") 2 >>> Builder.modify (Proxy :: Proxy "y") (_ + 1) ]
  log (show (map (\builder -> Builder.build builder { x: 0 }) (Array.drop 1 builders)))
  let reshapers = [ Builder.rename (Proxy :: Proxy "x") (Proxy :: Proxy "z") >>> Builder.delete (Proxy :: Proxy "w") ]
  log (show (map (\builder -> Builder.build builder { w: "gone", x: 5 }) (Array.drop 0 reshapers)))
  log (show merged)
  log (show unioned)
  log (show (Record.merge { a: 1, m: "left" } { m: "right", z: 26 }))
  log (show (Record.union { b: 2 } { a: 1, c: 3 }))
  log (show (Record.disjointUnion { a: 1 } { b: "two" }))
  log (show (Record.nub (Record.merge { k: 1 } { k: 2 })))
  log (show (unsafeUnion { q: 1, r: 2 } { p: 0, r: 99 } :: { p :: Int, q :: Int, r :: Int }))
  log (show (Record.rename (Proxy :: Proxy "old") (Proxy :: Proxy "new") { old: 7, other: 8 }))
  log (show (Record.modify (Proxy :: Proxy "n") (_ + 1) { n: 41 }))
  log (show (Record.get (Proxy :: Proxy "n") { n: 41 }))
  log (show (Record.equal { a: 1, b: "x" } { a: 1, b: "x" }))
