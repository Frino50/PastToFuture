package
{
   import Game.System.GameObject.Ammo.Bomb;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol240")]
   public dynamic class bomb_mc extends Bomb
   {
      
      public function bomb_mc()
      {
         super();
         addFrameScript(4,this.frame5,23,this.frame24);
      }
      
      internal function frame5() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame24() : *
      {
         stop();
      }
   }
}

