module Library where

import Prelude

import Record.Builder (Builder, build, delete, insert, merge, modify, rename)
import Type.Proxy (Proxy(..))

adjust :: forall a. (Int -> a) -> Builder { x :: Int } { x :: a, y :: Int }
adjust f = modify (Proxy :: _ "x") f <<< insert (Proxy :: _ "y") 7

overwrite :: (Int -> Int) -> Builder { x :: Int } { x :: Int }
overwrite f = modify (Proxy :: _ "x") f >>> merge { x: 9 }

replace :: (Int -> Int) -> Int -> { x :: Int }
replace f n = build (overwrite f) { x: n }

handler :: (Int -> Int) -> Builder { x :: Int } { x :: Int, run :: Int -> Int }
handler f = insert (Proxy :: _ "run") f

resetHooks :: Array (Int -> Int) -> Builder { port :: Int } { port :: Int, hooks :: Array (Int -> Int) }
resetHooks hooks = insert (Proxy :: _ "hooks") hooks >>> merge { hooks: [] }

config :: Array (Int -> Int) -> Int -> { port :: Int, hooks :: Array (Int -> Int) }
config hooks port = build (resetHooks hooks) { port }

initial :: Int
initial = ((_ + 1) <$> (_ * 3)) 5

configured :: Int -> { port :: Int, hooks :: Array (Int -> Int) }
configured port = config [ \q -> initial + q ] port

y :: Proxy "y"
y = Proxy

withY :: Int -> Builder { x :: Int } { x :: Int, y :: Int }
withY n = insert (Proxy :: _ "y") n

options :: Int -> Builder {} { port :: Int }
options n = insert (Proxy :: _ "port") n >>> modify (Proxy :: _ "port") (_ + 1)

reshape :: Int -> Builder { x :: Int } { y :: Int }
reshape value =
  insert (Proxy :: _ "unused") value
    >>> rename (Proxy :: _ "x") (Proxy :: _ "y")
    >>> delete (Proxy :: _ "unused")
