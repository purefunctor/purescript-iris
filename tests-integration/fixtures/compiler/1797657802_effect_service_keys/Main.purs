module Main where

import Cache (Cache)
import Iris.Effect (class ServiceKey)
import Type.Proxy (Proxy(..))

newtype User = User Int

type Alias = User

key :: forall service key. ServiceKey service key => Proxy service -> Proxy key
key _ = Proxy

plain :: Proxy "Main.User"
plain = key (Proxy :: Proxy User)

synonym :: Proxy "Main.User"
synonym = key (Proxy :: Proxy Alias)

applied = key (Proxy :: Proxy (Cache User))

nested = key (Proxy :: Proxy (Cache (Cache User)))

primitive = key (Proxy :: Proxy Int)

polymorphic service = key service

instantiated :: Proxy "Cache.Cache Main.User"
instantiated = polymorphic (Proxy :: Proxy (Cache User))

record = key (Proxy :: Proxy { name :: String })

function = key (Proxy :: Proxy (Int -> Int))
