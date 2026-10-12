package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Devil extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Devil()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 125)
            {
               mGF.soundMgr.playSoundEffect("se_tornado2",0.9);
            }
            if(this.currentFrame == 128 || this.currentFrame == 136 || this.currentFrame == 144 || this.currentFrame == 152 || this.currentFrame == 160 || this.currentFrame == 168 || this.currentFrame == 176 || this.currentFrame == 184 || this.currentFrame == 192 || this.currentFrame == 200 || this.currentFrame == 208)
            {
               if(setHitTest(this,this.boxHit,5,0.2,"fly",1,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.slashEffect(clip.x - 50,clip.y - 70,2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.slashEffect(clip.x + 50,clip.y - 70,2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike",0.5);
               }
            }
            if(this.currentFrame == 124)
            {
               mGF.soundMgr.playSoundEffect("se_swing3",0.7);
            }
            if(this.currentFrame >= 128 && this.currentFrame <= 210)
            {
               setDashMove(2);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

