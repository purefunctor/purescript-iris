module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Record as Record
import Record.Unsafe (unsafeDelete, unsafeGet, unsafeHas, unsafeSet)
import Type.Proxy (Proxy(..))

extended :: { added :: Int, x :: Int }
extended = unsafeSet "added" 1 { x: 1 }

fromEmpty :: { first :: String }
fromEmpty = unsafeSet "first" "value" {}

replaced :: { x :: Int, y :: Int }
replaced = unsafeSet "y" 20 { x: 1, y: 2 }

main :: Effect Unit
main = do
  log (show extended)
  log (show fromEmpty)
  log (show replaced)
  log (show (unsafeSet "a" 0 (unsafeSet "z" 26 { m: 13 }) :: { a :: Int, m :: Int, z :: Int }))
  log (show (Record.insert (Proxy :: Proxy "b") 2 { a: 1, c: 3 }))
  log (show (Record.set (Proxy :: Proxy "a") "one" { a: 1, c: 3 }))
  log (show (Record.delete (Proxy :: Proxy "a") { a: 1, c: 3 }))
  log (show (unsafeHas "a" { a: 1 }) <> show (unsafeHas "b" { a: 1 }) <> show (unsafeGet "a" { a: 5 } :: Int))
  log (show (unsafeDelete "a" { a: 1, b: 2 } :: { b :: Int }))
