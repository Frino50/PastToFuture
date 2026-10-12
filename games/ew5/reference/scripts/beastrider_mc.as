package
{
   import Game.System.GameObject.Character.BeastRider;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2002")]
   public dynamic class beastrider_mc extends BeastRider
   {
      
      public function beastrider_mc()
      {
         super();
         addFrameScript(33,this.frame34,57,this.frame58,124,this.frame125,144,this.frame145,155,this.frame156,165,this.frame166,184,this.frame185,228,this.frame229);
      }
      
      internal function frame34() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame58() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame125() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame145() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame156() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame166() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame185() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame229() : *
      {
         stop();
      }
   }
}

