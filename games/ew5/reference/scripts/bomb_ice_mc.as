package
{
   import Game.System.GameObject.Ammo.BombIce;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5645")]
   public dynamic class bomb_ice_mc extends BombIce
   {
      
      public function bomb_ice_mc()
      {
         super();
         addFrameScript(3,this.frame4,15,this.frame16);
      }
      
      internal function frame4() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame16() : *
      {
         stop();
      }
   }
}

