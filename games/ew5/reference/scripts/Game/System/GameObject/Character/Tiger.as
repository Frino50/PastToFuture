package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Tiger extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Tiger()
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
            if(this.currentFrame == 61 || this.currentFrame == 65 || this.currentFrame == 68 || this.currentFrame == 89 || this.currentFrame == 93 || this.currentFrame == 96)
            {
               if(setHitTest(this,this.boxHit,5,0.4,"stun",1,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     if(this.currentFrame == 61)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 70,clip.y - 70,2,-1);
                     }
                     if(this.currentFrame == 65)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 200,clip.y - 100,2,-1);
                     }
                     if(this.currentFrame == 68)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 300,clip.y - 50,2,-1);
                     }
                     if(this.currentFrame == 89)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 300,clip.y - 70,2,-1);
                     }
                     if(this.currentFrame == 93)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 200,clip.y - 100,2,-1);
                     }
                     if(this.currentFrame == 96)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 70,clip.y - 50,2,-1);
                     }
                  }
                  else
                  {
                     if(this.currentFrame == 61)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 70,clip.y - 70,2,1);
                     }
                     if(this.currentFrame == 65)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 200,clip.y - 100,2,1);
                     }
                     if(this.currentFrame == 68)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 300,clip.y - 50,2,1);
                     }
                     if(this.currentFrame == 89)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 300,clip.y - 70,2,1);
                     }
                     if(this.currentFrame == 93)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 200,clip.y - 100,2,1);
                     }
                     if(this.currentFrame == 96)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 70,clip.y - 50,2,1);
                     }
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab3",0.5);
               }
            }
            if(this.currentFrame == 68)
            {
               mGF.soundMgr.playSoundEffect("hit_ground3",1);
            }
            if(this.currentFrame == 96)
            {
               mGF.soundMgr.playSoundEffect("hit_ground3",1);
            }
            if(this.currentFrame == 61)
            {
               mGF.soundMgr.playSoundEffect("se_swing7",0.7);
            }
            if(this.currentFrame == 89)
            {
               mGF.soundMgr.playSoundEffect("se_swing7",0.7);
            }
            if(this.currentFrame == 57)
            {
               mGF.soundMgr.playSoundEffect("voice_tiger",0.4);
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

