package
{
   import Game.System.GameObject.Character.HeroKnight;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol812")]
   public dynamic class heroknight_mc extends HeroKnight
   {
      
      public function heroknight_mc()
      {
         super();
         addFrameScript(28,this.frame29,60,this.frame61,136,this.frame137,156,this.frame157,167,this.frame168,177,this.frame178,196,this.frame197,231,this.frame232);
      }
      
      internal function frame29() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame61() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame137() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame157() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame168() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame178() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame197() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame232() : *
      {
         stop();
      }
   }
}

